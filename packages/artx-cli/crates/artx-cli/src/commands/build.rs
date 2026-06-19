//! Build command — generates tokens for one or all domains.
//!
//! # Usage
//!
//! ```sh
//! artx build                    # Build all domains
//! artx build typography         # Build specific domain
//! artx build --format css       # Override format for all
//! artx build --dry-run          # Preview without writing
//! ```

use std::fs;

use anyhow::{bail, Context, Result};

use artx_core::domain::naming::TokenNaming;
use artx_core::domain::typography::compute::compute_all;
use artx_core::ports::renderer::RenderContext;
use artx_core::ports::source::TokenSource;
use artx_source_yaml::YamlSource;

use crate::config::{Config, DomainConfig, SourceType};
use crate::output::{self, OutputFormat};

/// Build command options.
pub struct BuildOptions {
    /// Specific domain to build (None = all domains)
    pub domain: Option<String>,

    /// Override output format (applies to all)
    pub format: Option<String>,

    /// Print output instead of writing files
    pub dry_run: bool,

    /// Suppress success messages
    pub quiet: bool,
}

/// Executes the build command.
pub fn execute(config: &Config, options: BuildOptions) -> Result<()> {
    let domains_to_build: Vec<(&String, &DomainConfig)> = if let Some(ref name) = options.domain {
        // Build specific domain
        match config.domains.get(name) {
            Some(domain) => vec![(name, domain)],
            None => {
                let available: Vec<_> = config.domain_names();
                bail!(
                    "Unknown domain '{}'. Available: {}",
                    name,
                    available.join(", ")
                );
            }
        }
    } else {
        // Build all domains
        config.domains.iter().collect()
    };

    if domains_to_build.is_empty() {
        bail!("No domains configured in artx.config.yaml");
    }

    for (name, domain) in domains_to_build {
        build_domain(name, domain, config, &options)?;
    }

    Ok(())
}

/// Builds a single domain.
fn build_domain(
    name: &str,
    domain: &DomainConfig,
    config: &Config,
    options: &BuildOptions,
) -> Result<()> {
    // Determine which formats to build
    let formats: Vec<String> = if let Some(ref fmt) = options.format {
        vec![fmt.clone()]
    } else {
        domain.output.formats.clone()
    };

    // Currently only typography is supported
    match name {
        "typography" => build_typography(domain, config, &formats, options),
        _ => {
            if !options.quiet {
                eprintln!("⚠ Domain '{}' is not yet supported, skipping", name);
            }
            Ok(())
        }
    }
}

/// Builds typography tokens.
fn build_typography(
    domain: &DomainConfig,
    config: &Config,
    formats: &[String],
    options: &BuildOptions,
) -> Result<()> {
    // Verify source type
    if domain.source.source_type != SourceType::Yaml {
        bail!("Only YAML source type is currently supported for typography");
    }

    // Create source adapter
    let mut source = YamlSource::new(domain.source.config.clone());

    if let Some(ref scales_path) = domain.source.scales {
        source = source.with_scales(scales_path.clone());
    }

    if let Some(ref bp_path) = domain.source.breakpoints {
        source = source.with_breakpoints(bp_path.clone());
    }

    // Load and compute tokens
    let input = source.load_typography()?;
    let tokens = compute_all(&input)?;

    // Create naming config
    let naming = TokenNaming::new(
        domain.naming.static_pattern.as_deref(),
        domain.naming.working_pattern.as_deref(),
    );

    // Create render context
    let context = RenderContext {
        prefix: config.settings.prefix.clone(),
        subject: domain.subject.clone(),
        viewports: input.viewports.clone(),
        breakpoints: input.breakpoints.clone(),
    };

    // Render each format
    for format_str in formats {
        let format = OutputFormat::from_str(format_str)?;
        let renderer = output::select_renderer(&format);

        let output_str = renderer.render(&tokens, &naming, &context)?;

        if options.dry_run {
            if formats.len() > 1 {
                println!("// === {} ===\n", format_str.to_uppercase());
            }
            println!("{}", output_str);
        } else {
            let sub_dir = domain.output.directory.join(renderer.output_subdir());
            fs::create_dir_all(&sub_dir)
                .with_context(|| format!("Failed to create directory: {}", sub_dir.display()))?;

            let out_path = sub_dir.join(format!(
                "{}.{}",
                domain.output.filename,
                renderer.extension()
            ));

            fs::write(&out_path, &output_str)
                .with_context(|| format!("Failed to write file: {}", out_path.display()))?;

            if !options.quiet {
                println!("✓ Generated {}", out_path.display());
            }
        }
    }

    Ok(())
}

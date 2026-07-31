//! Clean command — removes generated output files.
//!
//! # Usage
//!
//! ```sh
//! artx clean                     # Clean all domains
//! artx clean typography          # Clean specific domain
//! ```

use crate::container::Container;
use std::fs;

use anyhow::{bail, Context, Result};

use crate::config::{Config, DomainConfig};
use crate::output::{self, OutputFormat};

/// Clean command options.
pub struct CleanOptions {
    /// Specific domain to clean (None = all domains)
    pub domain: Option<String>,

    /// Suppress success messages
    pub quiet: bool,
}

/// Executes the clean command.
pub fn execute(_container: &Container, config: &Config, options: CleanOptions) -> Result<()> {
    let domains_to_clean: Vec<(&String, &DomainConfig)> = if let Some(ref name) = options.domain {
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
        config.domains.iter().collect()
    };

    if domains_to_clean.is_empty() {
        bail!("No domains configured in artx.config.yaml");
    }

    for (name, domain) in domains_to_clean {
        clean_domain(name, domain, &options)?;
    }

    Ok(())
}

/// Cleans a single domain's output.
fn clean_domain(name: &str, domain: &DomainConfig, options: &CleanOptions) -> Result<()> {
    if domain.output.paths.is_empty() {
        let output_dir = &domain.output.directory;

        if output_dir.exists() {
            let display_path = output_dir
                .canonicalize()
                .unwrap_or_else(|_| output_dir.clone());

            fs::remove_dir_all(output_dir).with_context(|| {
                format!("Failed to remove directory: {}", display_path.display())
            })?;

            if !options.quiet {
                println!("✓ Cleaned {} ({})", name, display_path.display());
            }
        } else if !options.quiet {
            println!(
                "Nothing to clean for {} — {} does not exist",
                name,
                output_dir.display()
            );
        }

        return Ok(());
    }

    let mut cleaned_any = false;

    for format_str in &domain.output.formats {
        let format = OutputFormat::from_str(format_str)?;
        let renderer = output::select_renderer(&format);
        let out_path = domain.output.output_path_for(
            format.as_str(),
            renderer.output_subdir(),
            renderer.extension(),
        );

        if out_path.exists() {
            let display_path = out_path.canonicalize().unwrap_or_else(|_| out_path.clone());
            fs::remove_file(&out_path)
                .with_context(|| format!("Failed to remove file: {}", display_path.display()))?;
            cleaned_any = true;
        }
    }

    if !options.quiet {
        if cleaned_any {
            println!("✓ Cleaned {}", name);
        } else {
            println!("Nothing to clean for {} — no generated files found", name);
        }
    }

    Ok(())
}

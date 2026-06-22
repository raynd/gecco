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
use std::path::Path;

use anyhow::{bail, Context, Result};

use artx_core::domain::naming::TokenNaming;
use artx_core::domain::dtcg::{
    DimensionValue, FontFamilyValue, ResolvedTokenBatch, TokenValue, to_legacy_batch,
};
use artx_core::domain::resolver::resolve_batch;
use artx_core::ports::pipeline::PipelineConfig;
use artx_core::ports::renderer::RenderContext;
use artx_generate::{ScaleConfig, ScaleGenerator, TypographyGenerator};
use artx_parser::parse_file;
use artx_source_yaml::YamlSource;

use crate::config::{Config, DomainConfig, GenerateConfig, SourceType};
use crate::output::{self, OutputFormat};
use crate::pipelines;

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
    if domain.source.source_type == SourceType::File {
        return build_domain_new(name, domain, config, options);
    }

    build_domain_legacy(name, domain, config, options)
}

fn build_domain_legacy(
    name: &str,
    domain: &DomainConfig,
    config: &Config,
    options: &BuildOptions,
) -> Result<()> {
    // Get the pipeline for this domain
    let pipeline = match pipelines::get_pipeline(name) {
        Some(p) => p,
        None => {
            if !options.quiet {
                eprintln!("⚠ Domain '{}' is not yet supported, skipping", name);
            }
            return Ok(());
        }
    };

    // Determine which formats to build
    let formats: Vec<String> = if let Some(ref fmt) = options.format {
        vec![fmt.clone()]
    } else {
        domain.output.formats.clone()
    };

    // Create pipeline config
    let mut pipeline_config = PipelineConfig {
        source_path: domain.source.config.clone(),
        extra_sources: std::collections::HashMap::new(),
        source_type: "yaml".to_string(),
    };

    if let Some(ref scales_path) = domain.source.scales {
        pipeline_config.extra_sources.insert("scales".to_string(), scales_path.clone());
    }

    if let Some(ref bp_path) = domain.source.breakpoints {
        pipeline_config
            .extra_sources
            .insert("breakpoints".to_string(), bp_path.clone());
    }

     // Build tokens via pipeline
     let batch = pipeline.build(&pipeline_config)?;

     // Skip if batch is empty (shouldn't happen, but be safe)
     if batch.is_empty() {
         return Ok(());
     }

     // Create naming config
    let naming = TokenNaming::new(
        domain.naming.static_pattern.as_deref(),
        domain.naming.working_pattern.as_deref(),
    );

     // Create render context
     // Extract viewports from responsive tokens
     let mut viewports = Vec::new();
      
     // Load breakpoints from YamlSource
     let mut source = YamlSource::new(domain.source.config.clone());
     if let Some(ref bp_path) = domain.source.breakpoints {
         source = source.with_breakpoints(bp_path.clone());
     }
     let breakpoints = source.load_breakpoints()?;

     for token in batch.responsive_tokens() {
         if let artx_core::domain::models::TokenScope::Responsive { viewport } = &token.scope {
             if !viewports.contains(viewport) {
                 viewports.push(viewport.clone());
             }
         }
     }

     let context = RenderContext {
         prefix: config.settings.prefix.clone(),
         subject: domain.subject.clone(),
         viewports,
         breakpoints,
     };

     let num_formats = formats.len();

     // Render each format
     for format_str in formats {
         let format = OutputFormat::from_str(&format_str)?;
         let renderer = output::select_renderer(&format);

         let output_str = renderer.render(&batch, &naming, &context)?;

         if options.dry_run {
           if num_formats > 1 {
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

fn build_domain_new(
    _name: &str,
    domain: &DomainConfig,
    config: &Config,
    options: &BuildOptions,
) -> Result<()> {
    if let Some(ref gen_config) = domain.generate {
        run_generation(gen_config, &domain.source.config)?;
    }

    let parsed = parse_file(&domain.source.config)
        .with_context(|| format!("Failed to parse: {}", domain.source.config.display()))?;
    let resolved = resolve_batch(parsed).context("Failed to resolve token references")?;
    let batch = to_legacy_batch(&resolved);

    if batch.is_empty() {
        return Ok(());
    }

    let mut viewports = Vec::new();
    for token in batch.responsive_tokens() {
        if let artx_core::domain::models::TokenScope::Responsive { viewport } = &token.scope {
            if !viewports.contains(viewport) {
                viewports.push(viewport.clone());
            }
        }
    }

    let breakpoints = load_breakpoints(domain)?;

    let naming = TokenNaming::new(
        domain.naming.static_pattern.as_deref(),
        domain.naming.working_pattern.as_deref(),
    );

    let context = RenderContext {
        prefix: config.settings.prefix.clone(),
        subject: domain.subject.clone(),
        viewports,
        breakpoints,
    };

    let formats: Vec<String> = if let Some(ref fmt) = options.format {
        vec![fmt.clone()]
    } else {
        domain.output.formats.clone()
    };

    let num_formats = formats.len();

    for format_str in formats {
        let format = OutputFormat::from_str(&format_str)?;
        let renderer = output::select_renderer(&format);
        let output_str = renderer.render(&batch, &naming, &context)?;

        if options.dry_run {
            if num_formats > 1 {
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

fn run_generation(gen_config: &GenerateConfig, output_path: &Path) -> Result<()> {
    let ratio = TypographyGenerator::preset_ratio(&gen_config.scale)
        .unwrap_or_else(|_| gen_config.scale.parse::<f64>().unwrap_or(1.25));

    let config = ScaleConfig {
        ratio,
        base: DimensionValue {
            value: gen_config.base_value,
            unit: gen_config.base_unit.clone(),
        },
        steps: gen_config.steps.clone(),
        font_family: gen_config
            .font_family
            .as_ref()
            .map(|f| FontFamilyValue::Multiple(f.clone())),
        font_weights: None,
        line_heights: None,
        viewports: gen_config.viewports.clone(),
        responsive: gen_config.responsive.clone(),
        breakpoints: gen_config.breakpoints.clone(),
        step_responsive: None,
    };

    let batch = ScaleGenerator::new(config)
        .generate()
        .context("Scale generation failed")?;
    let yaml = serialize_generated_batch(&batch)?;

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(output_path, yaml)
        .with_context(|| format!("Failed to write generated tokens: {}", output_path.display()))?;

    Ok(())
}

fn serialize_generated_batch(batch: &ResolvedTokenBatch) -> Result<String> {
    let mut root = serde_yaml::Mapping::new();

    for token in &batch.tokens {
        insert_generated_token(&mut root, &token.path, &token.token_type, &token.value)?;
    }

    serde_yaml::to_string(&root).context("Failed to serialize generated batch")
}

fn insert_generated_token(
    root: &mut serde_yaml::Mapping,
    path: &str,
    token_type: &artx_core::domain::dtcg::TokenType,
    value: &TokenValue,
) -> Result<()> {
    let parts: Vec<&str> = path.split('.').collect();
    if parts.is_empty() {
        return Ok(());
    }

    let mut current = root;
    for part in &parts[..parts.len() - 1] {
        let key = serde_yaml::Value::String((*part).to_string());
        if !current.contains_key(&key) {
            current.insert(key.clone(), serde_yaml::Value::Mapping(serde_yaml::Mapping::new()));
        }
        current = current
            .get_mut(&key)
            .and_then(serde_yaml::Value::as_mapping_mut)
            .context("Failed to build generated token structure")?;
    }

    let mut token_map = serde_yaml::Mapping::new();
    token_map.insert(
        serde_yaml::Value::String("$type".to_string()),
        serde_yaml::Value::String(match token_type {
            artx_core::domain::dtcg::TokenType::Dimension => "dimension".to_string(),
            artx_core::domain::dtcg::TokenType::Number => "number".to_string(),
            _ => "string".to_string(),
        }),
    );
    token_map.insert(
        serde_yaml::Value::String("$value".to_string()),
        token_value_to_yaml(value),
    );

    current.insert(
        serde_yaml::Value::String(parts[parts.len() - 1].to_string()),
        serde_yaml::Value::Mapping(token_map),
    );

    Ok(())
}

fn token_value_to_yaml(value: &TokenValue) -> serde_yaml::Value {
    match value {
        TokenValue::Dimension(dimension) => {
            let mut value_map = serde_yaml::Mapping::new();
            value_map.insert(
                serde_yaml::Value::String("value".to_string()),
                serde_yaml::to_value(dimension.value).unwrap_or(serde_yaml::Value::Null),
            );
            value_map.insert(
                serde_yaml::Value::String("unit".to_string()),
                serde_yaml::Value::String(dimension.unit.clone()),
            );
            serde_yaml::Value::Mapping(value_map)
        }
        TokenValue::Number(number) => serde_yaml::to_value(number).unwrap_or(serde_yaml::Value::Null),
        TokenValue::String(string) => serde_yaml::Value::String(string.clone()),
        _ => serde_yaml::Value::String(String::new()),
    }
}

fn load_breakpoints(domain: &DomainConfig) -> Result<std::collections::HashMap<String, String>> {
    if let Some(ref gen_config) = domain.generate {
        if let Some(ref breakpoints) = gen_config.breakpoints {
            return Ok(breakpoints.clone());
        }
    }

    let Some(path) = domain.source.breakpoints.as_ref() else {
        return Ok(std::collections::HashMap::new());
    };

    let parsed = parse_file(path)
        .with_context(|| format!("Failed to parse breakpoints: {}", path.display()))?;
    let resolved = resolve_batch(parsed).context("Failed to resolve breakpoint tokens")?;

    Ok(resolved
        .tokens
        .iter()
        .filter_map(|token| {
            let name = token.path.strip_prefix("breakpoint.")?;
            let value = match &token.value {
                TokenValue::Dimension(d) => format!("{}{}", d.value, d.unit),
                TokenValue::String(s) => s.clone(),
                TokenValue::Number(n) => n.to_string(),
                _ => return None,
            };
            Some((name.to_string(), value))
        })
        .collect())
}

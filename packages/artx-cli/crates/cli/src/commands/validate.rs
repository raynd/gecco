//! Validate command — validates configuration without generating output.
//!
//! # Usage
//!
//! ```sh
//! artx validate                  # Validate all domains
//! artx validate typography       # Validate specific domain
//! ```

use crate::container::Container;
use anyhow::{bail, Context, Result};
use artx_adapter_tokens_file::parse_file_with_source;
use artx_adapter_tokens_scale::TypographyGenerator;
use artx_domain_tokens::ast::TokenRegistry;
use artx_port_inbound::TokenSource;
use std::path::Path;

use crate::config::{Config, DomainConfig, GenerateConfig};

const MIN_TYPOGRAPHY_STEPS: usize = 8;

/// Validate command options.
pub struct ValidateOptions {
    /// Specific domain to validate (None = all domains)
    pub domain: Option<String>,

    /// Suppress success messages
    pub quiet: bool,
}

/// Executes the validate command.
pub fn execute(container: &Container, config: &Config, options: ValidateOptions) -> Result<()> {
    let domains_to_validate: Vec<(&String, &DomainConfig)> = if let Some(ref name) = options.domain
    {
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

    if domains_to_validate.is_empty() {
        bail!("No domains configured in artx.config.yaml");
    }

    let mut all_valid = true;

    for (name, domain) in domains_to_validate {
        match validate_domain(container, name, domain) {
            Ok(()) => {
                if !options.quiet {
                    println!("✓ {} is valid", name);
                }
            }
            Err(e) => {
                eprintln!("✗ {} validation failed: {}", name, e);
                all_valid = false;
            }
        }
    }

    if all_valid {
        Ok(())
    } else {
        bail!("One or more domains failed validation")
    }
}

/// Validates a single domain.
fn validate_domain(container: &Container, name: &str, domain: &DomainConfig) -> Result<()> {
    if let Some(ref generate) = domain.generate {
        validate_generate_config(name, generate)?;
    }

    // Figma source: validate config completeness and perform a full fetch +
    // transform to catch auth/schema errors before build.
    if matches!(domain.source.source_type, crate::config::SourceType::Figma) {
        let figma = domain.source.figma.as_ref().ok_or_else(|| {
            anyhow::anyhow!(
                "Domain '{}': source.type is 'figma' but source.figma config is missing",
                name
            )
        })?;

        if std::env::var(&figma.pat_env).is_err() {
            bail!(
                "Domain '{}': environment variable '{}' (source.figma.pat_env) is not set",
                name,
                figma.pat_env
            );
        }

        let options = artx_adapter_tokens_figma::FigmaSourceOptions {
            collections: figma.collections.clone(),
            scope_filter: figma.scope_filter.clone(),
            mode_map: figma.mode_map.clone(),
            published_only: figma.published_only,
            base_url: figma.base_url.clone(),
            types: figma
                .types
                .iter()
                .map(|t| artx_adapter_tokens_figma::FigmaTypeMappingOption {
                    scope: t.scope.clone(),
                    domain_type: t.domain_type.clone(),
                })
                .collect(),
            breakpoints_from: figma.breakpoints_from.clone(),
            responsive_mode: figma.responsive_mode.clone(),
        };

        let mut parsed = artx_adapter_tokens_figma::fetch_and_transform(
            &figma.file_key,
            &figma.pat_env,
            &options,
            figma.mode.as_deref(),
        )
        .with_context(|| format!("Failed to fetch tokens from figma file '{}'", figma.file_key))?;
        parsed
            .resolve_aliases()
            .context("Failed to resolve token references")?;
        parsed
            .evaluate_expressions()
            .context("Failed to evaluate token expressions")?;
        return Ok(());
    }

    // DTCG resolver source: validate by resolving it fully.
    if let Some(resolver_path) = &domain.source.resolver {
        if !resolver_path.exists() {
            bail!(
                "Resolver document not found for '{}': {}",
                name,
                resolver_path.display()
            );
        }
        let mut parsed = artx_adapter_tokens_file::resolver::resolve_responsive(
            resolver_path,
            &domain.source.viewport_modifier,
        )
        .with_context(|| format!("Failed to resolve {}", resolver_path.display()))?;
        parsed
            .resolve_aliases()
            .context("Failed to resolve token references")?;
        parsed
            .evaluate_expressions()
            .context("Failed to evaluate token expressions")?;
        return Ok(());
    }

    if domain.generate.is_none() && !domain.source.config.as_ref().is_some_and(|c| c.exists()) {
        bail!(
            "Source config file not found for '{}': {}",
            name,
            domain
                .source
                .config
                .as_ref()
                .map(|c| c.display().to_string())
                .unwrap_or_else(|| "<none>".to_string())
        );
    }

    for override_path in &domain.source.overrides {
        if !override_path.exists() {
            bail!(
                "Override file not found for '{}': {}",
                name,
                override_path.display()
            );
        }
    }

    if let Some(config_path) = domain.source.config.as_ref().filter(|c| c.exists()) {
        if name == "typography" {
            validate_typography_root_type_safety(config_path)?;
            for override_path in &domain.source.overrides {
                validate_typography_root_type_safety(override_path)?;
            }
        }

        let source = container.get_tokens_file_source();
        let mut parsed = parse_and_merge_sources(source.as_ref(), domain)
            .with_context(|| format!("Failed to parse {}", config_path.display()))?;
        parsed
            .resolve_aliases()
            .context("Failed to resolve token references")?;
        parsed
            .evaluate_expressions()
            .context("Failed to evaluate token expressions")?;
    }

    if let Some(ref breakpoints) = domain.source.breakpoints {
        let source = container.get_tokens_file_source();
        let mut parsed = parse_file_with_source(source.as_ref(), breakpoints)
            .with_context(|| format!("Failed to parse {}", breakpoints.display()))?;
        parsed
            .resolve_aliases()
            .context("Failed to resolve breakpoint references")?;
        parsed
            .evaluate_expressions()
            .context("Failed to evaluate breakpoint expressions")?;
    }

    if let Some(ref scales) = domain.source.scales {
        if !scales.exists() {
            bail!("Scales file not found for '{}': {}", name, scales.display());
        }
    }

    Ok(())
}

fn parse_and_merge_sources(
    source: &dyn TokenSource,
    domain: &DomainConfig,
) -> Result<TokenRegistry> {
    let config_path =
        domain.source.config.as_ref().ok_or_else(|| {
            anyhow::anyhow!("Domain source requires either 'config' or 'resolver'")
        })?;

    let mut merged = parse_file_with_source(source, config_path)
        .with_context(|| format!("Failed to parse {}", config_path.display()))?;

    for override_path in &domain.source.overrides {
        let override_registry = parse_file_with_source(source, override_path)
            .with_context(|| format!("Failed to parse {}", override_path.display()))?;
        merged = artx_domain_tokens::merge_override(merged, override_registry);
    }

    Ok(merged)
}

fn validate_typography_root_type_safety(path: &Path) -> Result<()> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read {}", path.display()))?;

    if let Ok(root) = serde_json::from_str::<serde_json::Value>(&content) {
        if has_typography_root_type_with_font_group_json(&root) {
            bail!(
                "Invalid root '$type: typography' in '{}': mixed files must not set root typography type when containing 'font' tokens",
                path.display()
            );
        }
        return Ok(());
    }

    let root: serde_yaml::Value = serde_yaml::from_str(&content)
        .with_context(|| format!("Failed to parse {}", path.display()))?;
    if has_typography_root_type_with_font_group_yaml(&root) {
        bail!(
            "Invalid root '$type: typography' in '{}': mixed files must not set root typography type when containing 'font' tokens",
            path.display()
        );
    }

    Ok(())
}

fn has_typography_root_type_with_font_group_json(root: &serde_json::Value) -> bool {
    let Some(obj) = root.as_object() else {
        return false;
    };
    let root_is_typography = obj
        .get("$type")
        .and_then(|value| value.as_str())
        .map(|value| value == "typography")
        .unwrap_or(false);
    root_is_typography && obj.contains_key("font")
}

fn has_typography_root_type_with_font_group_yaml(root: &serde_yaml::Value) -> bool {
    let Some(map) = root.as_mapping() else {
        return false;
    };
    let root_is_typography = map
        .get(serde_yaml::Value::String("$type".to_string()))
        .and_then(|value| value.as_str())
        .map(|value| value == "typography")
        .unwrap_or(false);
    let has_font_group = map.contains_key(serde_yaml::Value::String("font".to_string()));
    root_is_typography && has_font_group
}

fn validate_generate_config(domain_name: &str, generate: &GenerateConfig) -> Result<()> {
    if !matches!(generate.strategy.as_str(), "scale" | "modular-scale") {
        bail!(
            "Unsupported generation strategy for '{}': {}",
            domain_name,
            generate.strategy
        );
    }

    if generate.steps.len() < MIN_TYPOGRAPHY_STEPS {
        bail!(
            "Typography generation requires at least {} steps; found {}",
            MIN_TYPOGRAPHY_STEPS,
            generate.steps.len()
        );
    }

    let ratio = TypographyGenerator::preset_ratio(&generate.scale).or_else(|_| {
        generate
            .scale
            .parse::<f64>()
            .context("Scale must be a valid preset name or numeric ratio")
    })?;
    if ratio <= 0.0 {
        bail!("Scale ratio must be greater than 0; found {}", ratio);
    }

    Ok(())
}

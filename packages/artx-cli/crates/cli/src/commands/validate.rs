//! Validate command — validates configuration without generating output.
//!
//! # Usage
//!
//! ```sh
//! artx validate                  # Validate all domains
//! artx validate typography       # Validate specific domain
//! ```

use std::collections::HashMap;
use std::path::Path;

use crate::container::Container;
use anyhow::{bail, Context, Result};
use artx_adapter_tokens_file::parse_file_with_source;
use artx_domain_tokens::ast::TokenRegistry;
use artx_port_inbound::TokenSource;

use crate::config::{Config, DomainConfig};

/// Validate command options.
pub struct ValidateOptions {
    /// Specific domain to validate (None = all domains)
    pub domain: Option<String>,

    /// Suppress success messages
    pub quiet: bool,
}

/// Executes the validate command.
pub fn execute(container: &Container, config: &Config, options: ValidateOptions) -> Result<()> {
    let mut domains_to_validate = super::select_domains(config, &options.domain)?;

    if domains_to_validate.is_empty() {
        bail!("No domains configured in artx.config.yaml");
    }

    // `config.domains` is a HashMap — sort for a deterministic message order.
    domains_to_validate.sort_by(|a, b| a.0.cmp(b.0));

    // Same project-wide breakpoint contract as `build` (a declared
    // `breakpoints` domain's registry), so validation matches the build.
    let contract = crate::commands::build::load_contract(container, config, options.quiet);

    let mut all_valid = true;

    for (name, domain) in domains_to_validate {
        match validate_domain(
            container,
            config,
            name,
            domain,
            contract.as_ref().map(|c| &c.map),
        ) {
            Ok(()) => {
                if !options.quiet {
                    if let Some(figma) = &domain.source.figma {
                        println!(
                            "✓ Connected to Figma file '{}' for domain '{}'",
                            figma.file_key, name
                        );
                    }
                    println!("✓ {} is valid", name);
                }
            }
            Err(e) => {
                eprintln!("✗ {} validation failed: {:#}", name, e);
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
fn validate_domain(
    container: &Container,
    config: &Config,
    name: &str,
    domain: &DomainConfig,
    contract: Option<&HashMap<String, String>>,
) -> Result<()> {
    if let Some(ref generate) = domain.generate {
        crate::commands::build::generation::validate_generate_config(name, generate)?;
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

        let options = figma.to_source_options();

        // Ensure the DTCG materialization target directory exists and is
        // writable — `artx build` writes normalized DTCG schema files here
        // before re-ingesting them, so a read-only or unresolvable path is a
        // build-time failure we can surface at validate time.
        if let Err(e) = ensure_writable_dir(&figma.tokens_dir) {
            bail!(
                "Domain '{}': source.figma.tokens_dir '{}' is not writable: {}",
                name,
                figma.tokens_dir.display(),
                e
            );
        }
        let mut parsed = artx_adapter_tokens_figma::fetch_and_transform(
            &figma.file_key,
            &figma.pat_env,
            &options,
            figma.mode.as_deref(),
        )
        .with_context(|| {
            format!(
                "Failed to fetch tokens from figma file '{}'",
                figma.file_key
            )
        })?;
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
        // The breakpoint contract (project-wide, with the per-domain fallback) is
        // the single source of truth for the responsive axis; resolve in its
        // mobile-first order so validation matches the build's cascade.
        let breakpoints = crate::commands::build::viewport::load_breakpoints(
            container, config, domain, contract,
        )?;
        // A declared axis is the single source of order + canonical names;
        // without one the legacy contract-derived px-sort applies.
        let viewport_order = if config.settings.viewports.is_empty() {
            crate::commands::build::viewport::project_viewport_order(&breakpoints)
        } else {
            config.settings.viewports.labels()
        };
        let mut parsed = artx_adapter_tokens_file::resolver::resolve_responsive(
            resolver_path,
            &domain.source.viewport_modifier,
            &viewport_order,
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

/// Ensures `dir` exists and is writable, creating it (and parents) as needed.
///
/// Used by `artx validate` for Figma domains so a read-only or unresolvable
/// `source.figma.tokens_dir` is caught before `artx build` fails mid-run.
fn ensure_writable_dir(dir: &Path) -> std::io::Result<()> {
    if dir.exists() {
        // Probe writability without clobbering existing materialized files.
        std::fs::write(dir.join(".artx-write-probe"), b"")
            .and_then(|()| std::fs::remove_file(dir.join(".artx-write-probe")))
            .map(|()| ())
    } else {
        std::fs::create_dir_all(dir)?;
        let probe = dir.join(".artx-write-probe");
        std::fs::write(&probe, b"")?;
        std::fs::remove_file(&probe)?;
        Ok(())
    }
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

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

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::container::Container;
use artx_adapter_tokens_file::{self};
use artx_adapter_tokens_scale::{ScaleConfig, ScaleGenerator, TypographyGenerator};
use artx_domain_tokens::ast::{
    collect_viewports, project_registry_tokens, DimensionValue, FontFamilyValue, TokenRegistry,
    TokenType, TokenValue,
};
use artx_domain_tokens::{ProcessedTokens, TokenNaming};
use artx_port_inbound::TokenSource;
use artx_port_outbound::{FileSink, RenderContext};

use crate::config::{Config, DomainConfig, GenerateConfig, SourceType};
use crate::output::OutputFormat;

const MIN_TYPOGRAPHY_STEPS: usize = 8;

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
pub fn execute(container: &Container, config: &Config, options: BuildOptions) -> Result<()> {
    let domains_to_build: Vec<(&String, &DomainConfig)> = if let Some(ref name) = options.domain {
        // Build specific domain
        match config.domains.get(name) {
            Some(domain) => vec![(name, domain)],
            None => {
                let available: Vec<_> = config.domain_names();
                anyhow::bail!(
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
        anyhow::bail!("No domains configured in artx.config.yaml");
    }

    let sink = container.get_sink();

    for (name, domain) in domains_to_build {
        build_domain(container, name, domain, config, &options, sink.as_ref())?;
    }

    Ok(())
}

/// Builds a single domain.
fn build_domain(
    container: &Container,
    name: &str,
    domain: &DomainConfig,
    config: &Config,
    options: &BuildOptions,
    sink: &dyn FileSink,
) -> Result<()> {
    if let Some(gen_config) = &domain.generate {
        let target = domain.source.config.as_ref().ok_or_else(|| {
            anyhow::anyhow!("Generated domain requires source.config as the output token path")
        })?;
        run_generation(gen_config, target)?;
    }

    let mut resolved = if matches!(domain.source.source_type, SourceType::Figma) {
        fetch_figma_registry(domain)?
    } else {
        let source = container.get_tokens_file_source();
        parse_domain_source(source.as_ref(), domain)?
    };
    resolved
        .resolve_aliases()
        .context("Failed to resolve token references")?;
    resolved
        .evaluate_expressions()
        .context("Failed to evaluate token expressions")?;

    let naming = TokenNaming::new(
        domain.naming.static_pattern.as_deref(),
        domain.naming.working_pattern.as_deref(),
    );

    let breakpoints = load_breakpoints(container, domain)?;

    let context = RenderContext {
        prefix: config.settings.prefix.clone(),
        subject: domain.subject.clone(),
        viewports: Vec::new(),
        breakpoints: breakpoints.clone(),
        viewport_aliases: HashMap::new(),
    };

    let formats: Vec<String> = if let Some(ref fmt) = options.format {
        vec![fmt.clone()]
    } else {
        domain.output.formats.clone()
    };

    let num_formats = formats.len();

    // Run domain handlers when available for validation/metadata.
    let handler_registry = container.handlers();
    let mut render_tokens = ProcessedTokens::new(name, resolved.clone());

    if let Some(handler) = handler_registry.get(name) {
        match handler.process(resolved.clone(), &naming) {
            Ok(processed_tokens) => {
                if let Err(e) = handler.validate(&processed_tokens) {
                    if !options.quiet {
                        eprintln!("⚠ Domain validation warning for '{}': {}", name, e);
                    }
                }
                render_tokens = processed_tokens;
            }
            Err(e) => {
                if !options.quiet {
                    eprintln!("⚠ Domain processing failed for '{}': {}", name, e);
                }
            }
        }
    }

    let projected = project_registry_tokens(&resolved);
    if projected.is_empty() {
        return Ok(());
    }

    let mut context = context;
    context.viewports = resolve_viewport_order(&config.settings, domain, &projected, &breakpoints);
    context.viewport_aliases =
        resolve_viewport_aliases(&config.settings.viewport_aliases, &context.viewports);
    if name == "typography" {
        if let Some(gen_config) = &domain.generate {
            let ratio = resolve_scale_ratio(&gen_config.scale)?;
            render_tokens = render_tokens
                .with_metadata("scale_name", gen_config.scale.clone())
                .with_metadata("scale_ratio", ratio.to_string())
                .with_metadata(
                    "scale_base",
                    format!("{}{}", gen_config.base_value, gen_config.base_unit),
                );
        }
    }

    for format_str in formats {
        let format = OutputFormat::from_str(&format_str)?;
        let renderer = container.renderer(format.as_str()).ok_or_else(|| {
            anyhow::anyhow!("No renderer registered for format '{}'", format.as_str())
        })?;
        let output_str = renderer.render(&render_tokens, &naming, &context)?;

        if options.dry_run {
            if num_formats > 1 {
                println!("// === {} ===\n", format_str.to_uppercase());
            }
            println!("{}", output_str);
        } else {
            let out_path = domain.output.output_path_for(
                format.as_str(),
                renderer.output_subdir(),
                renderer.extension(),
            );

            sink.ensure_dir(&out_path).with_context(|| {
                format!("Failed to ensure directory for: {}", out_path.display())
            })?;

            sink.write(&out_path, &output_str)
                .with_context(|| format!("Failed to write file: {}", out_path.display()))?;

            if !options.quiet {
                println!("✓ Generated {}", out_path.display());
            }
        }
    }

    Ok(())
}

fn run_generation(gen_config: &GenerateConfig, output_path: &Path) -> Result<()> {
    ensure_supported_generation_strategy(&gen_config.strategy)?;
    ensure_minimum_typography_steps(gen_config)?;
    let ratio = resolve_scale_ratio(&gen_config.scale)
        .with_context(|| format!("Invalid typography scale '{}'", gen_config.scale))?;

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

    fs::write(output_path, yaml).with_context(|| {
        format!(
            "Failed to write generated tokens: {}",
            output_path.display()
        )
    })?;

    Ok(())
}

fn parse_domain_source(source: &dyn TokenSource, domain: &DomainConfig) -> Result<TokenRegistry> {
    // DTCG resolver: file/mode-based responsive composition takes precedence.
    if let Some(resolver_path) = &domain.source.resolver {
        return artx_adapter_tokens_file::resolver::resolve_responsive(
            resolver_path,
            &domain.source.viewport_modifier,
        )
        .with_context(|| format!("Failed to resolve: {}", resolver_path.display()));
    }

    let config_path =
        domain.source.config.as_ref().ok_or_else(|| {
            anyhow::anyhow!("Domain source requires either 'config' or 'resolver'")
        })?;

    let mut merged = artx_adapter_tokens_file::parse_file_with_source(source, config_path)
        .with_context(|| format!("Failed to parse: {}", config_path.display()))?;

    for override_path in &domain.source.overrides {
        let override_registry =
            artx_adapter_tokens_file::parse_file_with_source(source, override_path).with_context(
                || format!("Failed to parse override: {}", override_path.display()),
            )?;
        merged = artx_domain_tokens::merge_override(merged, override_registry);
    }

    Ok(merged)
}

/// Fetches and transforms a Figma-sourced domain's tokens using
/// `source.figma.*` config. Uses `source.figma.mode` (if set) to select a
/// specific theme/mode; otherwise uses each variable's collection default.
fn fetch_figma_registry(domain: &DomainConfig) -> Result<TokenRegistry> {
    let figma = domain.source.figma.as_ref().ok_or_else(|| {
        anyhow::anyhow!("Domain source.type is 'figma' but source.figma config block is missing")
    })?;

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

    artx_adapter_tokens_figma::fetch_and_transform(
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
    })
}

fn resolve_scale_ratio(scale: &str) -> Result<f64> {
    TypographyGenerator::preset_ratio(scale).or_else(|_| {
        scale
            .parse::<f64>()
            .context("Scale must be a valid preset name or numeric ratio")
    })
}

fn ensure_supported_generation_strategy(strategy: &str) -> Result<()> {
    if !matches!(strategy, "scale" | "modular-scale") {
        anyhow::bail!("Unsupported generation strategy: {}", strategy);
    }
    Ok(())
}

fn ensure_minimum_typography_steps(gen_config: &GenerateConfig) -> Result<()> {
    if gen_config.steps.len() < MIN_TYPOGRAPHY_STEPS {
        anyhow::bail!(
            "Typography generation requires at least {} steps; found {}",
            MIN_TYPOGRAPHY_STEPS,
            gen_config.steps.len()
        );
    }
    Ok(())
}

fn serialize_generated_batch(batch: &TokenRegistry) -> Result<String> {
    let mut root = serde_yaml::Mapping::new();

    for token in &batch.tokens {
        insert_generated_token(&mut root, &token.path, &token.token_type, &token.value)?;
    }

    serde_yaml::to_string(&root).context("Failed to serialize generated batch")
}

fn insert_generated_token(
    root: &mut serde_yaml::Mapping,
    path: &str,
    token_type: &TokenType,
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
            current.insert(
                key.clone(),
                serde_yaml::Value::Mapping(serde_yaml::Mapping::new()),
            );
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
            TokenType::Dimension => "dimension".to_string(),
            TokenType::Number => "number".to_string(),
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
            serde_yaml::Value::String(format!("{}{}", dimension.value, dimension.unit))
        }
        TokenValue::Number(number) => {
            serde_yaml::to_value(number).unwrap_or(serde_yaml::Value::Null)
        }
        TokenValue::String(string) => serde_yaml::Value::String(string.clone()),
        _ => serde_yaml::Value::String(String::new()),
    }
}

fn load_breakpoints(
    container: &Container,
    domain: &DomainConfig,
) -> Result<std::collections::HashMap<String, String>> {
    if let Some(ref gen_config) = domain.generate {
        if let Some(ref breakpoints) = gen_config.breakpoints {
            return Ok(breakpoints.clone());
        }
    }

    let Some(path) = domain.source.breakpoints.as_ref() else {
        return Ok(std::collections::HashMap::new());
    };

    let source = container.get_tokens_file_source();
    let mut resolved = artx_adapter_tokens_file::parse_file_with_source(source.as_ref(), path)
        .with_context(|| format!("Failed to parse breakpoints: {}", path.display()))?;
    resolved
        .resolve_aliases()
        .context("Failed to resolve breakpoint tokens")?;
    resolved
        .evaluate_expressions()
        .context("Failed to evaluate breakpoint token expressions")?;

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

fn resolve_viewport_order(
    settings: &crate::config::Settings,
    domain: &DomainConfig,
    projected: &[artx_domain_tokens::ast::RenderToken],
    breakpoints: &std::collections::HashMap<String, String>,
) -> Vec<String> {
    let mut ordered = Vec::new();

    if let Some(gen) = &domain.generate {
        if let Some(vps) = &gen.viewports {
            ordered.extend(vps.clone());
        }
    }

    for vp in &settings.viewport_order {
        if !ordered.contains(vp) {
            ordered.push(vp.clone());
        }
    }

    if ordered.is_empty() && !breakpoints.is_empty() {
        let mut pairs: Vec<(String, f64)> = breakpoints
            .iter()
            .map(|(name, value)| (name.clone(), parse_length_value(value)))
            .collect();
        pairs.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        ordered.extend(pairs.into_iter().map(|(name, _)| name));
    }

    for vp in collect_viewports(projected) {
        if !ordered.contains(&vp) {
            ordered.push(vp);
        }
    }

    ordered
}

fn resolve_viewport_aliases(
    configured: &HashMap<String, String>,
    ordered: &[String],
) -> HashMap<String, String> {
    ordered
        .iter()
        .filter_map(|vp| configured.get(vp).map(|alias| (vp.clone(), alias.clone())))
        .collect()
}

fn parse_length_value(value: &str) -> f64 {
    let trimmed = value.trim();
    if let Some(px) = trimmed.strip_suffix("px") {
        return px.trim().parse::<f64>().unwrap_or(f64::MAX);
    }
    if let Some(rem) = trimmed.strip_suffix("rem") {
        return rem
            .trim()
            .parse::<f64>()
            .map(|v| v * 16.0)
            .unwrap_or(f64::MAX);
    }
    if let Some(em) = trimmed.strip_suffix("em") {
        return em
            .trim()
            .parse::<f64>()
            .map(|v| v * 16.0)
            .unwrap_or(f64::MAX);
    }
    trimmed.parse::<f64>().unwrap_or(f64::MAX)
}

//! Build command — generates tokens for one or all domains.
//!
//! # Usage
//!
//! ```sh
//! artx build                     # Build all domains
//! artx build typography          # Build specific domain
//! artx build --format css        # Override format for all
//! artx build --dry-run           # Preview without writing
//! ```
//!
//! This module is the build pipeline's orchestrator. Each stage lives in its own
//! sub-module (`generation`, `source`, `viewport`); `build_domain` simply runs
//! them in order.

use std::collections::HashMap;

use anyhow::{Context, Result};

use crate::container::Container;
use artx_domain_tokens::ast::project_registry_tokens;
use artx_domain_tokens::{ProcessedTokens, TokenNaming};
use artx_port_outbound::{FileSink, RenderContext};

use crate::config::{Config, DomainConfig};
use crate::output::OutputFormat;

pub mod generation;
pub mod source;
pub mod viewport;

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
    let domains_to_build = super::select_domains(config, &options.domain)?;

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
///
/// Runs the pipeline stages in order:
/// 1. **generate** — expand a scale/typography preset into a token file (pre-step)
/// 2. **ingest** — fetch (Figma) or parse (file/resolver) into a raw registry
/// 3. **resolve** — resolve aliases and evaluate expressions
/// 4. **context** — build the render context (breakpoints, viewports, aliases)
/// 5. **handlers** — run domain handlers for validation/metadata
/// 6. **render** — render each output format and write through the `FileSink`
fn build_domain(
    container: &Container,
    name: &str,
    domain: &DomainConfig,
    config: &Config,
    options: &BuildOptions,
    sink: &dyn FileSink,
) -> Result<()> {
    // 1. Generation pre-step: expand the preset into the domain's token file.
    if let Some(gen_config) = &domain.generate {
        let target = domain.source.config.as_ref().ok_or_else(|| {
            anyhow::anyhow!("Generated domain requires source.config as the output token path")
        })?;
        generation::run_generation(gen_config, target, sink)?;
    }

    // 2. Ingest: Figma fetch + DTCG materialization + re-ingest, or
    //    file/resolver parse (+ overrides).
    //
    // The breakpoint contract is the single source of truth for the responsive
    // axis, so its mobile-first viewport order is computed *before* ingest: the
    // resolver re-read and the DTCG materializer both need it to order viewports
    // exactly like the `@media` output below.
    let breakpoints = viewport::load_breakpoints(container, config, domain)?;
    let viewport_order = viewport::project_viewport_order(&breakpoints);

    let source = container.get_tokens_file_source();
    let mut resolved = source::ingest(
        source.as_ref(),
        domain,
        container.dtcg_writer(),
        &viewport_order,
    )?;

    // 3. Resolve aliases and evaluate expressions.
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

    // 4. Build the render context. The breakpoints map and the project-wide
    // viewport order were loaded before ingest (the responsive axis is shared by
    // every stage, not just render); the responsive fields that need them are
    // finalized after projection below.
    let mut context = RenderContext {
        prefix: config.settings.prefix.clone(),
        subject: domain.subject.clone(),
        viewports: Vec::new(),
        breakpoints,
        viewport_aliases: HashMap::new(),
    };

    let formats: Vec<String> = if let Some(ref fmt) = options.format {
        vec![fmt.clone()]
    } else {
        domain.output.formats.clone()
    };
    let num_formats = formats.len();

    // 5. Run domain handlers for validation/metadata.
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

    // Bail early when there is nothing to render.
    let projected = project_registry_tokens(&resolved);
    if projected.is_empty() {
        return Ok(());
    }

    // Finalize the responsive context. The viewport order is the same
    // project-wide (breakpoint-derived) order used at ingest, so every stage —
    // resolver re-read, DTCG materializer, and `@media` output — stays on one
    // breakpoint contract even when Figma collections define extra viewports.
    context.viewports = viewport_order;
    context.viewport_aliases =
        viewport::resolve_viewport_aliases(&config.settings.viewport_aliases, &context.viewports);
    if name == "typography" {
        if let Some(gen_config) = &domain.generate {
            let ratio = generation::resolve_scale_ratio(&gen_config.scale)?;
            render_tokens = render_tokens
                .with_metadata("scale_name", gen_config.scale.clone())
                .with_metadata("scale_ratio", ratio.to_string())
                .with_metadata(
                    "scale_base",
                    format!("{}{}", gen_config.base_value, gen_config.base_unit),
                );
        }
    }

    // 6. Render each output format and write through the FileSink.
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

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
use artx_domain_tokens::ast::{project_registry_tokens, RenderScope, TokenRegistry};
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

/// The project-wide breakpoint contract, sourced from a declared
/// `breakpoints` domain.
///
/// A project whose config declares a domain named `breakpoints` needs no
/// `settings.breakpoints` file pointer: the contract is that domain's own
/// registry, ingested in the same build. That keeps the viewport names and
/// pixel thresholds on one source of truth (the domain's source, e.g. the
/// Figma API) and removes the circularity of a config pointing at one of its
/// own domains' materialized output — and the build-order race that implies.
pub(crate) struct BreakpointContract {
    /// The `breakpoints` domain's resolved registry — reused when that domain
    /// is itself selected, so its source is fetched exactly once per build.
    pub registry: TokenRegistry,
    /// `viewport name → pixel threshold` (e.g. `vpsm → "480px"`).
    pub map: HashMap<String, String>,
}

/// Loads the project-wide breakpoint contract from a declared `breakpoints`
/// domain, if the project has one.
///
/// Soft-fail on purpose: a missing PAT or a failed fetch warns and degrades to
/// the legacy sources (`settings.breakpoints` file → `source.breakpoints` →
/// `generate.breakpoints`), so a static-only build never breaks because the
/// contract source is unreachable.
pub(crate) fn load_contract(
    container: &Container,
    config: &Config,
    quiet: bool,
) -> Option<BreakpointContract> {
    let domain = config.domains.get("breakpoints")?;

    if let Some(figma) = &domain.source.figma {
        if std::env::var(&figma.pat_env).is_err() {
            eprintln!(
                "⚠ Breakpoint contract unavailable: environment variable '{}' (the `breakpoints` domain's PAT) is not set — responsive domains fall back to file/generate sources or axis `min_width` literals",
                figma.pat_env
            );
            return None;
        }
    }

    let source = container.get_tokens_file_source();
    let sink = container.get_sink();

    // Mirror the per-domain ingest: generation pre-step, then ingest. The
    // order follows the declared axis (the only order source available
    // up-front); a single-mode `breakpoints` domain — the common case — is
    // order-independent.
    if let Some(gen_config) = &domain.generate {
        let Some(target) = domain.source.config.as_ref() else {
            eprintln!("⚠ Breakpoint contract unavailable: generated `breakpoints` domain requires source.config");
            return None;
        };
        if let Err(e) = generation::run_generation(gen_config, target, sink.as_ref()) {
            eprintln!("⚠ Breakpoint contract unavailable: generation failed for the `breakpoints` domain: {e}");
            return None;
        }
    }

    let viewport_order = if config.settings.viewports.is_empty() {
        Vec::new()
    } else {
        config.settings.viewports.labels()
    };

    let mut registry = match source::ingest(
        source.as_ref(),
        domain,
        container.dtcg_writer(),
        &viewport_order,
    ) {
        Ok(registry) => registry,
        Err(e) => {
            eprintln!("⚠ Breakpoint contract unavailable: failed to ingest the `breakpoints` domain: {e:#} — responsive domains fall back to file/generate sources or axis `min_width` literals");
            return None;
        }
    };
    if let Err(e) = registry.resolve_aliases() {
        eprintln!("⚠ Breakpoint contract unavailable: failed to resolve the `breakpoints` domain's aliases: {e}");
        return None;
    }
    if let Err(e) = registry.evaluate_expressions() {
        eprintln!("⚠ Breakpoint contract unavailable: failed to evaluate the `breakpoints` domain's expressions: {e}");
        return None;
    }

    let map = viewport::breakpoints_from_registry(&registry);
    if map.is_empty() {
        eprintln!("⚠ The `breakpoints` domain emitted no `breakpoint.*` tokens — no breakpoint contract available");
        return None;
    }

    if !quiet {
        if let Some(figma) = &domain.source.figma {
            println!(
                "✓ Connected to Figma file '{}' for breakpoint contract",
                figma.file_key
            );
        }
    }

    Some(BreakpointContract { registry, map })
}

/// Executes the build command.
pub fn execute(container: &Container, config: &Config, options: BuildOptions) -> Result<()> {
    let mut domains_to_build = super::select_domains(config, &options.domain)?;

    if domains_to_build.is_empty() {
        anyhow::bail!("No domains configured in artx.config.yaml");
    }

    // `config.domains` is a HashMap — sort for a deterministic build (and
    // message) order across runs.
    domains_to_build.sort_by(|a, b| a.0.cmp(b.0));

    let sink = container.get_sink();
    let started_at = std::time::Instant::now();

    if !options.quiet && !options.dry_run {
        let noun = if domains_to_build.len() == 1 {
            "domain"
        } else {
            "domains"
        };
        println!("Building {} {noun}", domains_to_build.len());
    }

    // The project-wide breakpoint contract, computed once, up-front: a
    // declared `breakpoints` domain's registry — independent of the per-domain
    // order below and of any materialized file on disk.
    let contract = load_contract(container, config, options.quiet);

    let mut files_written = 0usize;

    for (name, domain) in domains_to_build {
        if !options.quiet && !options.dry_run {
            println!("\n▸ {name}");
        }

        // The `breakpoints` domain serves as the contract: reuse its up-front
        // registry instead of fetching its source twice.
        let pre_ingested = contract
            .as_ref()
            .filter(|_| name.as_str() == "breakpoints")
            .map(|c| &c.registry);
        files_written += build_domain(
            container,
            name,
            domain,
            config,
            &options,
            sink.as_ref(),
            pre_ingested,
            contract.as_ref().map(|c| &c.map),
        )?;
    }

    if !options.quiet && !options.dry_run {
        let noun = if files_written == 1 { "file" } else { "files" };
        println!(
            "\n✓ Build complete — {} {noun} in {:.2}s",
            files_written,
            started_at.elapsed().as_secs_f32()
        );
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
    pre_ingested: Option<&TokenRegistry>,
    contract: Option<&HashMap<String, String>>,
) -> Result<usize> {
    // 1. Generation pre-step: expand the preset into the domain's token file.
    // (Idempotent — also safe when the registry below is pre-ingested.)
    if let Some(gen_config) = &domain.generate {
        let target = domain.source.config.as_ref().ok_or_else(|| {
            anyhow::anyhow!("Generated domain requires source.config as the output token path")
        })?;
        generation::run_generation(gen_config, target, sink)?;
    }

    // 2. Ingest: Figma fetch + DTCG materialization + re-ingest, or
    //    file/resolver parse (+ overrides).
    //
    // The responsive axis order is computed *before* ingest: the resolver
    // re-read, the DTCG materializer, and the `@media` output below must all
    // order viewports identically. A declared axis (`settings.viewports`) is
    // the single source of order + canonical names (position = identity, never
    // value-derived); without one the legacy contract-derived px-sort applies.
    let breakpoints = viewport::load_breakpoints(container, config, domain, contract)?;
    let viewport_order = if config.settings.viewports.is_empty() {
        viewport::project_viewport_order(&breakpoints)
    } else {
        config.settings.viewports.labels()
    };

    let source = container.get_tokens_file_source();
    let mut resolved = match pre_ingested {
        // The `breakpoints` domain was ingested up-front as the project-wide
        // contract — reuse that registry so its source is fetched exactly once.
        Some(registry) => registry.clone(),
        None => source::ingest(
            source.as_ref(),
            domain,
            container.dtcg_writer(),
            &viewport_order,
        )?,
    };
    if pre_ingested.is_none() && !options.quiet {
        if let Some(figma) = &domain.source.figma {
            println!("  ✓ connected to Figma file '{}'", figma.file_key);
        }
    }

    // 2b. With a declared axis, canonicalize every responsive scope onto it
    // (a scope no stop claims fails the build). Opt-in: without an axis the
    // registry passes through untouched, preserving legacy behavior.
    if !config.settings.viewports.is_empty() {
        viewport::normalize_scopes(&mut resolved, &config.settings.viewports, name)?;
    }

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
                        eprintln!("  ⚠ validation warning: {e}");
                    }
                }
                render_tokens = processed_tokens;
            }
            Err(e) => {
                if !options.quiet {
                    eprintln!("  ⚠ processing failed: {e}");
                }
            }
        }
    }

    // Bail early when there is nothing to render.
    let projected = project_registry_tokens(&resolved);
    if projected.is_empty() {
        return Ok(0);
    }

    // Finalize the responsive context. The viewport order is the same
    // project-wide (breakpoint-derived) order used at ingest, so every stage —
    // resolver re-read, DTCG materializer, and `@media` output — stays on one
    // breakpoint contract even when Figma collections define extra viewports.
    context.viewports = viewport_order;
    context.viewport_aliases =
        viewport::resolve_viewport_aliases(&config.settings.viewport_aliases, &context.viewports);

    // A stop with responsive tokens but no resolved threshold would otherwise
    // emit silently `:root`-only output — the exact gap the axis exists to
    // close, so surface it with an actionable fix hint.
    if !config.settings.viewports.is_empty() && !options.quiet {
        let scale = &config.settings.viewports;
        for (index, label) in scale.labels().iter().enumerate().skip(1) {
            let has_tokens = projected.iter().any(|token| {
                matches!(&token.scope, RenderScope::Responsive { viewport } if viewport == label)
            });
            if has_tokens && !context.breakpoints.contains_key(label) {
                eprintln!(
                    "  ⚠ viewport stop {index} ('{label}') has responsive tokens but no breakpoint threshold — add `min_width` to settings.viewports[{index}] or declare '{label}' in the breakpoints source"
                );
            }
        }
    }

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
    let mut written = 0usize;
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
            written += 1;

            // Auxiliary files (e.g. the manifest JSON schema) land in the same
            // directory as the primary output so their relative references —
            // like a manifest's `$schema` key — resolve offline.
            for (filename, content) in renderer.auxiliary_files() {
                let aux_path = out_path.with_file_name(filename);
                sink.write(&aux_path, content).with_context(|| {
                    format!("Failed to write auxiliary file: {}", aux_path.display())
                })?;
                if !options.quiet {
                    println!("  ✓ {}", aux_path.display());
                }
            }

            if !options.quiet {
                println!("  ✓ {}", out_path.display());
            }
        }
    }

    Ok(written)
}

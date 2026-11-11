//! Project build use case. All external work goes through configured ports.

use std::collections::{BTreeMap, HashMap};

use anyhow::{Context, Result};

use crate::output::{OutputFormat, OutputPlan};
use crate::ports::{BreakpointLoader, MissingGenerationTarget, RendererRegistry, TokenGenerator};
use crate::report::{BuildEvent, BuildReporter};
use crate::viewport::{self, ViewportScale};
use crate::{prepare_tokens, PreparationWarning, TokenLoader};
use artx_domain_tokens::ast::{project_registry_tokens, RenderScope, TokenRegistry};
use artx_domain_tokens::handlers::DomainHandler;
use artx_domain_tokens::TokenNaming;
use artx_port_outbound::{FileSink, RenderContext};

pub struct BuildProject<'a> {
    pub settings: BuildSettings,
    pub domains: BTreeMap<String, BuildDomain<'a>>,
}

pub struct BuildSettings {
    pub prefix: String,
    pub viewports: ViewportScale,
    pub viewport_aliases: HashMap<String, String>,
    pub breakpoints: Option<Box<dyn BreakpointLoader>>,
}

pub struct BuildDomain<'a> {
    pub source: Box<dyn TokenLoader + 'a>,
    pub generator: Option<Box<dyn TokenGenerator + 'a>>,
    pub handler: Option<&'a dyn DomainHandler>,
    pub breakpoints: Option<Box<dyn BreakpointLoader>>,
    pub generated_breakpoints: Option<HashMap<String, String>>,
    pub naming: TokenNaming,
    pub subject: String,
    pub output: OutputPlan,
    /// Optional driver-supplied label for successful source-connection events.
    pub source_description: Option<String>,
    /// Composition-time availability diagnostic for the optional contract.
    /// Normal selected-domain ingestion still attempts the source and fails normally.
    pub contract_unavailable: Option<String>,
}

#[derive(Default)]
pub struct BuildOptions {
    pub domain: Option<String>,
    pub format: Option<String>,
    /// Preview final artifacts only; generation and loading may still write sources.
    pub dry_run: bool,
}

/// Shared selection policy for drivers operating on the same project.
pub fn select_domain_names<'a>(
    names: impl Iterator<Item = &'a String>,
    filter: Option<&str>,
) -> Result<Vec<&'a String>> {
    let mut names: Vec<_> = names.collect();
    names.sort();
    if let Some(filter) = filter {
        if let Some(name) = names.iter().find(|name| name.as_str() == filter) {
            return Ok(vec![name]);
        }
        anyhow::bail!(
            "Unknown domain '{}'. Available: {}",
            filter,
            names
                .iter()
                .map(|name| name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    Ok(names)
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
pub struct BreakpointContract {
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
pub fn load_contract(
    project: &BuildProject<'_>,
    reporter: &mut dyn BuildReporter,
) -> Option<BreakpointContract> {
    let domain = project.domains.get("breakpoints")?;

    if let Some(reason) = &domain.contract_unavailable {
        reporter.report(BuildEvent::ProjectWarning(format!(
            "Breakpoint contract unavailable: {reason}"
        )));
        return None;
    }

    // Mirror the per-domain ingest: generation pre-step, then ingest. The
    // order follows the declared axis (the only order source available
    // up-front); a single-mode `breakpoints` domain — the common case — is
    // order-independent.
    if let Some(generator) = &domain.generator {
        if let Err(error) = generator.generate() {
            let message = if error.is::<MissingGenerationTarget>() {
                "Breakpoint contract unavailable: generated `breakpoints` domain requires source.config".to_string()
            } else {
                format!("Breakpoint contract unavailable: generation failed for the `breakpoints` domain: {error}")
            };
            reporter.report(BuildEvent::ProjectWarning(message));
            return None;
        }
    }

    let viewport_order = project.settings.viewports.labels();

    let mut registry = match domain.source.load(&viewport_order) {
        Ok(registry) => registry,
        Err(e) => {
            reporter.report(BuildEvent::ProjectWarning(format!("Breakpoint contract unavailable: failed to ingest the `breakpoints` domain: {e:#} — responsive domains fall back to file/generate sources or axis `min_width` literals")));
            return None;
        }
    };
    if let Err(e) = registry.resolve_aliases() {
        reporter.report(BuildEvent::ProjectWarning(format!("Breakpoint contract unavailable: failed to resolve the `breakpoints` domain's aliases: {e}")));
        return None;
    }
    if let Err(e) = registry.evaluate_expressions() {
        reporter.report(BuildEvent::ProjectWarning(format!("Breakpoint contract unavailable: failed to evaluate the `breakpoints` domain's expressions: {e}")));
        return None;
    }

    let map = viewport::breakpoints_from_registry(&registry);
    if map.is_empty() {
        reporter.report(BuildEvent::ProjectWarning("The `breakpoints` domain emitted no `breakpoint.*` tokens — no breakpoint contract available".to_string()));
        return None;
    }

    if let Some(description) = &domain.source_description {
        reporter.report(BuildEvent::SourceLoaded {
            description,
            contract: true,
        });
    }

    Some(BreakpointContract { registry, map })
}

/// Build selected domains sequentially. Earlier writes survive a later failure.
pub fn build_project(
    project: &BuildProject<'_>,
    options: &BuildOptions,
    renderers: &dyn RendererRegistry,
    sink: &dyn FileSink,
    reporter: &mut dyn BuildReporter,
) -> Result<usize> {
    let domains_to_build = select_domain_names(project.domains.keys(), options.domain.as_deref())?;

    if domains_to_build.is_empty() {
        anyhow::bail!("No domains configured in artx.config.yaml");
    }

    reporter.report(BuildEvent::Started(domains_to_build.len()));

    // The project-wide breakpoint contract, computed once, up-front: a
    // declared `breakpoints` domain's registry — independent of the per-domain
    // order below and of any materialized file on disk.
    let contract = load_contract(project, reporter);

    let mut files_written = 0usize;

    for name in domains_to_build {
        let domain = &project.domains[name];
        reporter.report(BuildEvent::DomainStarted(name));

        // The `breakpoints` domain serves as the contract: reuse its up-front
        // registry instead of fetching its source twice.
        let pre_ingested = contract
            .as_ref()
            .filter(|_| name.as_str() == "breakpoints")
            .map(|c| &c.registry);
        files_written += build_domain(
            name,
            domain,
            &project.settings,
            options,
            renderers,
            sink,
            reporter,
            pre_ingested,
            contract.as_ref().map(|c| &c.map),
        )?;
    }

    Ok(files_written)
}

/// Builds a single domain.
///
/// Runs the pipeline stages in order:
/// 1. **generate** — expand a scale/typography preset into a token file (pre-step)
/// 2. **ingest** — fetch (Figma) or parse (file/resolver) into a raw registry
/// 3. **prepare** — application use case resolves/evaluates and runs handlers
/// 4. **context** — build the render context (breakpoints, viewports, aliases)
/// 5. **render** — render each output format and write through the `FileSink`
#[allow(clippy::too_many_arguments)]
fn build_domain(
    name: &str,
    domain: &BuildDomain<'_>,
    settings: &BuildSettings,
    options: &BuildOptions,
    renderers: &dyn RendererRegistry,
    sink: &dyn FileSink,
    reporter: &mut dyn BuildReporter,
    pre_ingested: Option<&TokenRegistry>,
    contract: Option<&HashMap<String, String>>,
) -> Result<usize> {
    // 1. Generation pre-step: expand the preset into the domain's token file.
    // (Idempotent — also safe when the registry below is pre-ingested.)
    let metadata = domain
        .generator
        .as_ref()
        .map(|generator| generator.generate())
        .transpose()?;

    // 2. Ingest: Figma fetch + DTCG materialization + re-ingest, or
    //    file/resolver parse (+ overrides).
    //
    // The responsive axis order is computed *before* ingest: the resolver
    // re-read, the DTCG materializer, and the `@media` output below must all
    // order viewports identically. A declared axis (`settings.viewports`) is
    // the single source of order + canonical names (position = identity, never
    // value-derived); without one the legacy contract-derived px-sort applies.
    let breakpoints = viewport::load_breakpoints(settings, domain, contract, reporter)?;
    let viewport_order = if settings.viewports.is_empty() {
        viewport::project_viewport_order(&breakpoints)
    } else {
        settings.viewports.labels()
    };

    let mut resolved = match pre_ingested {
        // The `breakpoints` domain was ingested up-front as the project-wide
        // contract — reuse that registry so its source is fetched exactly once.
        Some(registry) => registry.clone(),
        None => domain.source.load(&viewport_order)?,
    };
    if pre_ingested.is_none() {
        if let Some(description) = &domain.source_description {
            reporter.report(BuildEvent::SourceLoaded {
                description,
                contract: false,
            });
        }
    }

    // 2b. With a declared axis, canonicalize every responsive scope onto it
    // (a scope no stop claims fails the build). Opt-in: without an axis the
    // registry passes through untouched, preserving legacy behavior.
    if !settings.viewports.is_empty() {
        viewport::normalize_scopes(&mut resolved, &settings.viewports, name)?;
    }

    let naming = &domain.naming;

    // 3. Prepare tokens without CLI or infrastructure dependencies.
    let prepared = prepare_tokens(name, resolved, naming, domain.handler)?;
    for warning in &prepared.warnings {
        let message = match warning {
            PreparationWarning::Processing(error) => {
                format!("processing failed: {error}")
            }
            PreparationWarning::Validation(error) => {
                format!("validation warning: {error}")
            }
        };
        reporter.report(BuildEvent::DomainWarning(message));
    }
    let mut render_tokens = prepared.processed;

    // 4. Build the render context. The breakpoints map and the project-wide
    // viewport order were loaded before ingest (the responsive axis is shared by
    // every stage, not just render); the responsive fields that need them are
    // finalized after projection below.
    let mut context = RenderContext {
        prefix: settings.prefix.clone(),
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

    // Bail early when there is nothing to render.
    let projected = project_registry_tokens(&prepared.resolved);
    if projected.is_empty() {
        return Ok(0);
    }

    // Finalize the responsive context. The viewport order is the same
    // project-wide (breakpoint-derived) order used at ingest, so every stage —
    // resolver re-read, DTCG materializer, and `@media` output — stays on one
    // breakpoint contract even when Figma collections define extra viewports.
    context.viewports = viewport_order;
    context.viewport_aliases =
        viewport::resolve_viewport_aliases(&settings.viewport_aliases, &context.viewports);

    // A stop with responsive tokens but no resolved threshold would otherwise
    // emit silently `:root`-only output — the exact gap the axis exists to
    // close, so surface it with an actionable fix hint.
    if !settings.viewports.is_empty() {
        let scale = &settings.viewports;
        for (index, label) in scale.labels().iter().enumerate().skip(1) {
            let has_tokens = projected.iter().any(|token| {
                matches!(&token.scope, RenderScope::Responsive { viewport } if viewport == label)
            });
            if has_tokens && !context.breakpoints.contains_key(label) {
                reporter.report(BuildEvent::DomainWarning(format!(
                    "viewport stop {index} ('{label}') has responsive tokens but no breakpoint threshold — add `min_width` to settings.viewports[{index}] or declare '{label}' in the breakpoints source"
                )));
            }
        }
    }

    if let Some(metadata) = metadata {
        for (key, value) in metadata {
            render_tokens = render_tokens.with_metadata(key, value);
        }
    }

    // 5. Render each output format and write through the FileSink.
    let mut written = 0usize;
    for format_str in formats {
        let format = OutputFormat::from_str(&format_str)?;
        let renderer = renderers.renderer(format.as_str()).ok_or_else(|| {
            anyhow::anyhow!("No renderer registered for format '{}'", format.as_str())
        })?;
        let output_str = renderer.render(&render_tokens, naming, &context)?;

        if options.dry_run {
            reporter.report(BuildEvent::Preview {
                format: &format_str,
                content: &output_str,
                multiple_formats: num_formats > 1,
            });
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
                reporter.report(BuildEvent::Written(&aux_path));
            }

            reporter.report(BuildEvent::Written(&out_path));
        }
    }

    Ok(written)
}

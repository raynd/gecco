//! Project build use case. All external work goes through configured ports.

use std::collections::BTreeMap;

use anyhow::{Context, Result};

use crate::output::{OutputFormat, OutputPlan};
use crate::ports::{RendererRegistry, TokenGenerator};
use crate::report::{BuildEvent, BuildReporter};
use crate::{prepare_tokens, PreparationWarning, TokenLoader};
use artx_domain_tokens::ast::{project_registry_tokens, TokenRegistry};
use artx_domain_tokens::handlers::DomainHandler;
use artx_domain_tokens::viewports::ViewportContract;
use artx_domain_tokens::TokenNaming;
use artx_port_outbound::{FileSink, RenderContext};

pub struct BuildProject<'a> {
    pub settings: BuildSettings,
    pub domains: BTreeMap<String, BuildDomain<'a>>,
}

pub struct BuildSettings {
    pub prefix: String,
}

pub struct BuildDomain<'a> {
    pub source: Box<dyn TokenLoader + 'a>,
    pub generator: Option<Box<dyn TokenGenerator + 'a>>,
    pub handler: Option<&'a dyn DomainHandler>,
    pub naming: TokenNaming,
    pub subject: String,
    pub output: OutputPlan,
    /// Optional driver-supplied label for successful source-connection events.
    pub source_description: Option<String>,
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

/// Loaded once before dependent domains; reused when rendering viewports.
pub struct LoadedViewports {
    pub registry: TokenRegistry,
    pub contract: ViewportContract,
}

/// An explicitly configured contract must be available and valid.
pub fn load_contract(
    project: &BuildProject<'_>,
    reporter: &mut dyn BuildReporter,
) -> Result<Option<LoadedViewports>> {
    let Some(domain) = project.domains.get("viewports") else {
        return Ok(None);
    };
    if let Some(generator) = &domain.generator {
        generator
            .generate()
            .context("Failed to generate viewport contract")?;
    }
    let mut registry = domain
        .source
        .load(&[])
        .context("Failed to load domains.viewports")?;
    registry
        .resolve_aliases()
        .context("Failed to resolve viewport aliases")?;
    registry
        .evaluate_expressions()
        .context("Failed to evaluate viewport expressions")?;
    let contract =
        ViewportContract::from_registry(&registry).context("Invalid domains.viewports contract")?;

    if let Some(description) = &domain.source_description {
        reporter.report(BuildEvent::SourceLoaded {
            description,
            contract: true,
        });
    }

    Ok(Some(LoadedViewports { registry, contract }))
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

    let loaded = load_contract(project, reporter)?;
    let contract = loaded
        .as_ref()
        .map(|loaded| loaded.contract.clone())
        .unwrap_or_default();

    let mut files_written = 0usize;

    for name in domains_to_build {
        let domain = &project.domains[name];
        reporter.report(BuildEvent::DomainStarted(name));

        let pre_ingested = loaded
            .as_ref()
            .filter(|_| name.as_str() == "viewports")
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
            &contract,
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
/// 4. **context** — build the render context from the viewport contract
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
    contract: &ViewportContract,
) -> Result<usize> {
    // 1. Generation pre-step: expand the preset into the domain's token file.
    // (Idempotent — also safe when the registry below is pre-ingested.)
    let metadata = domain
        .generator
        .as_ref()
        .map(|generator| generator.generate())
        .transpose()?;

    let resolved = match pre_ingested {
        // The `viewports` domain was ingested up-front as the project-wide
        // contract — reuse that registry so its source is fetched exactly once.
        Some(registry) => registry.clone(),
        None => domain.source.load(contract.names())?,
    };
    if pre_ingested.is_none() {
        if let Some(description) = &domain.source_description {
            reporter.report(BuildEvent::SourceLoaded {
                description,
                contract: false,
            });
        }
    }

    contract
        .validate_tokens(&resolved)
        .with_context(|| format!("Domain '{name}'"))?;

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

    let context = RenderContext {
        prefix: settings.prefix.clone(),
        subject: domain.subject.clone(),
        viewports: contract.names().to_vec(),
        viewport_widths: contract.min_widths().clone(),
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

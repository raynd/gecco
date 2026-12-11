use crate::{
    compile_component, ComponentRendererRegistry, ComponentSpecLoader, ResolvedTokenValue,
    TokenCatalogSource, TokenResolver,
};
use anyhow::{anyhow, Context, Result};
use domain_components::{Diagnostic, Severity, TargetProfile};
use port_artifacts::FileSink;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct CompileRequest {
    pub input: PathBuf,
    pub output: Option<PathBuf>,
    pub target: Option<String>,
    pub token_catalog: Option<PathBuf>,
    pub viewport: Option<String>,
}

#[derive(Debug, Default)]
pub struct CompileReport {
    pub component_count: usize,
    pub loaded_token_count: usize,
    pub diagnostics: Vec<Diagnostic>,
    pub generated_files: Vec<PathBuf>,
    pub capability_gaps: Vec<String>,
}

/// Load, validate, compile and deliver a component specification.
///
/// The token artifact is an explicit versioned contract. This use case never
/// loads token source files or imports token-engine types.
pub fn compile_project(
    request: &CompileRequest,
    specs: &dyn ComponentSpecLoader,
    catalogs: &dyn TokenCatalogSource,
    renderers: &dyn ComponentRendererRegistry,
    sink: &dyn FileSink,
) -> Result<CompileReport> {
    let spec = specs
        .load(&request.input)
        .with_context(|| format!("failed to load component spec {}", request.input.display()))?;
    let diagnostics = spec.validate();
    let errors = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity == Severity::Error)
        .count();
    if errors > 0 {
        anyhow::bail!(
            "component spec {} has {errors} validation error(s): {}",
            request.input.display(),
            diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.severity == Severity::Error)
                .map(|diagnostic| format!("[{}] {}", diagnostic.code, diagnostic.message))
                .collect::<Vec<_>>()
                .join("; ")
        );
    }

    let mut report = CompileReport {
        component_count: spec.components.len(),
        diagnostics,
        ..CompileReport::default()
    };
    let Some(target_name) = request.target.as_deref() else {
        return Ok(report);
    };
    let target = TargetProfile::builtin(target_name)
        .ok_or_else(|| anyhow!("unknown component target '{target_name}'"))?;
    let renderer = renderers
        .renderer(target_name)
        .ok_or_else(|| anyhow!("no renderer is registered for target '{target_name}'"))?;

    let catalog = match &request.token_catalog {
        Some(path) => {
            let catalog = catalogs
                .load(path)
                .with_context(|| format!("failed to load token catalog {}", path.display()))?;
            catalog
                .validate()
                .map_err(|error| anyhow!("invalid token catalog {}: {error}", path.display()))?;
            if let Some(viewport) = &request.viewport {
                if !catalog.viewports.contains(viewport) {
                    anyhow::bail!(
                        "viewport '{viewport}' is not declared by token catalog {}",
                        path.display()
                    );
                }
            }
            catalog
        }
        None => token_catalog::TokenCatalog::empty(),
    };
    let resolver = CatalogResolver {
        catalog: &catalog,
        viewport: request.viewport.as_deref(),
    };
    report.loaded_token_count = catalog.tokens.len();

    let output_dir = request
        .output
        .as_deref()
        .unwrap_or_else(|| Path::new("dist/components"));
    for component in &spec.components {
        let compiled = compile_component(component, &resolver);
        if !compiled.is_complete() {
            anyhow::bail!(
                "component {} references unresolved token path(s): {}",
                component.id,
                compiled.unresolved_tokens.join(", ")
            );
        }
        let artifact = renderer
            .render_component(&compiled.compiled, &target)
            .with_context(|| format!("failed to render component {}", component.id))?;
        let primary = output_dir.join(format!("{}.{}", component.id, renderer.extension()));
        write_artifact(sink, &primary, &artifact.code)?;
        report.generated_files.push(primary);

        if let Some(css) = artifact.css {
            let path = output_dir.join(format!("{}.css", component.id));
            write_artifact(sink, &path, &css)?;
            report.generated_files.push(path);
        }
        for (name, content) in artifact.auxiliary_files {
            let path = output_dir.join(name);
            write_artifact(sink, &path, &content)?;
            report.generated_files.push(path);
        }
        report.capability_gaps.extend(
            compiled
                .compiled
                .gaps_for(&target.name)
                .into_iter()
                .map(|gap| gap.describe()),
        );
    }

    Ok(report)
}

fn write_artifact(sink: &dyn FileSink, path: &Path, content: &str) -> Result<()> {
    sink.ensure_dir(path)?;
    sink.write(path, content)
        .with_context(|| format!("failed to write component artifact {}", path.display()))
}

struct CatalogResolver<'a> {
    catalog: &'a token_catalog::TokenCatalog,
    viewport: Option<&'a str>,
}

impl TokenResolver for CatalogResolver<'_> {
    fn resolve(&self, path: &str) -> Option<ResolvedTokenValue> {
        let (value, token_type) = self.catalog.resolve(path, self.viewport)?;
        Some(ResolvedTokenValue {
            path: path.to_string(),
            value: value.to_string(),
            token_type: Some(token_type.to_string()),
        })
    }

    fn name(&self) -> &'static str {
        "token-catalog"
    }
}

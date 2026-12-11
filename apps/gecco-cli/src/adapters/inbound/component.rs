//! CLI adapter for the component compiler application.

use anyhow::Result;
use application_components::ports::inbound::{compile_project, CompileRequest};
use std::path::PathBuf;

pub struct ComponentOptions {
    pub input: String,
    pub output: Option<String>,
    pub target: Option<String>,
    pub tokens: Option<String>,
    pub viewport: Option<String>,
    pub quiet: bool,
}

pub fn execute(container: &crate::container::Container, options: ComponentOptions) -> Result<()> {
    let request = CompileRequest {
        input: PathBuf::from(&options.input),
        output: options.output.map(PathBuf::from),
        target: options.target,
        token_catalog: options.tokens.map(PathBuf::from),
        viewport: options.viewport,
    };
    let sink = container.get_sink();
    let report = compile_project(
        &request,
        container.component_spec_source(),
        container.token_catalog_source(),
        container,
        sink.as_ref(),
    )?;

    if !options.quiet {
        for diagnostic in &report.diagnostics {
            println!(
                "  {} [{}] {}",
                diagnostic.severity, diagnostic.code, diagnostic.message
            );
        }
        println!(
            "✓ Component specification valid ({} component(s))",
            report.component_count
        );
        if let Some(target) = &request.target {
            if report.loaded_token_count > 0 {
                println!(
                    "  Loaded {} token(s) from catalog",
                    report.loaded_token_count
                );
            }
            for path in &report.generated_files {
                println!("  ✓ {}", path.display());
            }
            for gap in &report.capability_gaps {
                eprintln!("  ⚠ capability gap: {gap}");
            }
            if report.generated_files.is_empty() && report.component_count > 0 {
                println!("  No artifacts generated for target {target}");
            }
        }
    }

    Ok(())
}

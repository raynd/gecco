//! Convert a configured input into the serializer's document shape.

use crate::output::ArtifactOutput;
use crate::ports::{DocumentFormat, TokenSerializer};
use crate::TokenLoader;
use anyhow::{Context, Result};
use artx_port_outbound::FileSink;
use std::path::{Path, PathBuf};

pub struct ConvertOptions {
    pub input: PathBuf,
    pub output: Option<PathBuf>,
    pub format: Option<String>,
    pub stdout: bool,
}

pub fn convert_tokens(
    options: &ConvertOptions,
    source: &dyn TokenLoader,
    serializer: &dyn TokenSerializer,
    sink: &dyn FileSink,
) -> Result<ArtifactOutput> {
    let mut registry = source.load(&[]).context("Failed to parse input file")?;
    registry
        .resolve_aliases()
        .context("Failed to resolve references")?;
    registry
        .evaluate_expressions()
        .context("Failed to evaluate expressions")?;
    let format = match (&options.format, &options.output) {
        (Some(format), _) => format.clone(),
        (None, Some(path)) => infer_format(path)?,
        (None, None) => "json".to_string(),
    };
    let kind = match format.as_str() {
        "json" => DocumentFormat::Json,
        "yaml" => DocumentFormat::Yaml,
        _ => anyhow::bail!("Unsupported output format: {}", format),
    };
    let content = serializer.serialize(&registry, kind)?;
    if options.stdout {
        return Ok(ArtifactOutput::Preview(content));
    }
    let path = options
        .output
        .clone()
        .unwrap_or_else(|| options.input.with_extension(format));
    sink.write(&path, &content)
        .context("Failed to write output file")?;
    Ok(ArtifactOutput::Written(path))
}

fn infer_format(path: &Path) -> Result<String> {
    let ext = path
        .extension()
        .and_then(|extension| extension.to_str())
        .ok_or_else(|| anyhow::anyhow!("Cannot infer format from path: {}", path.display()))?;
    match ext.to_lowercase().as_str() {
        "json" => Ok("json".into()),
        "yaml" | "yml" => Ok("yaml".into()),
        _ => anyhow::bail!("Unsupported file extension: {}", ext),
    }
}

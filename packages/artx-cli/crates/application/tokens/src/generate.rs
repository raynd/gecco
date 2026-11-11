//! Standalone generation, distinct from configured project-build generation.

use crate::output::ArtifactOutput;
use crate::ports::{DocumentFormat, TokenSerializer};
use crate::TokenLoader;
use anyhow::{Context, Result};
use artx_port_outbound::FileSink;
use std::path::PathBuf;

pub struct GenerateOptions {
    pub domain: String,
    pub format: Option<String>,
    pub stdout: bool,
}

pub fn generate_tokens(
    options: &GenerateOptions,
    source: &dyn TokenLoader,
    serializer: &dyn TokenSerializer,
    sink: &dyn FileSink,
) -> Result<ArtifactOutput> {
    if options.domain != "typography" {
        anyhow::bail!("Domain not yet supported: {}", options.domain);
    }
    let tokens = source
        .load(&[])
        .context("Failed to generate typography tokens")?;
    let format = options.format.as_deref().unwrap_or("yaml");
    let kind = if format == "json" {
        DocumentFormat::Json
    } else {
        DocumentFormat::Yaml
    };
    let content = serializer.serialize(&tokens, kind)?;
    if options.stdout {
        return Ok(ArtifactOutput::Preview(content));
    }
    let path = PathBuf::from(format!("tokens/typography.tokens.{format}"));
    sink.write(&path, &content)
        .context("Failed to write token file")?;
    Ok(ArtifactOutput::Written(path))
}

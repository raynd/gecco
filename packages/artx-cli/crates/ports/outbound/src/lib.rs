//! Outbound adapter contracts.
//!
//! These traits define how the system emits data to the outside world.

use anyhow::Result;
use artx_domain_tokens::{ProcessedTokens, TokenNaming};
use std::collections::HashMap;

/// Context passed to renderers alongside computed tokens.
#[derive(Debug, Clone)]
pub struct RenderContext {
    pub prefix: String,
    pub subject: String,
    pub viewports: Vec<String>,
    pub breakpoints: HashMap<String, String>,
    pub viewport_aliases: HashMap<String, String>,
}

impl RenderContext {
    pub fn output_viewport<'a>(&'a self, viewport: &'a str) -> &'a str {
        self.viewport_aliases
            .get(viewport)
            .map(String::as_str)
            .unwrap_or(viewport)
    }
}

/// Outbound port for rendering computed tokens.
pub trait TokenRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String>;

    fn extension(&self) -> &str;
    fn output_subdir(&self) -> &str;
}

/// Outbound port — write content to a destination.
pub trait FileSink: Send + Sync {
    /// Write content to a specific path.
    fn write(&self, path: &std::path::Path, content: &str) -> Result<()>;

    /// Ensure the parent directory of the path exists.
    fn ensure_dir(&self, path: &std::path::Path) -> Result<()>;

    /// Human-readable sink name.
    fn name(&self) -> &'static str;
}

/// Outbound port — persist/store processed tokens.
pub trait TokenSink: Send + Sync {
    fn persist(&self, tokens: &ProcessedTokens) -> Result<()>;
    fn name(&self) -> &'static str;
}

/// Outbound port — publish/sync processed tokens to remote systems.
pub trait TokenPublish: Send + Sync {
    fn publish(&self, tokens: &ProcessedTokens) -> Result<()>;
    fn name(&self) -> &'static str;
}

/// Outbound port — emit report artifacts for processed tokens.
pub trait TokenReport: Send + Sync {
    fn report(&self, tokens: &ProcessedTokens) -> Result<String>;
    fn name(&self) -> &'static str;
}

/// Outbound port — render UI component AST to framework code.
///
/// Implements the component domain rendering pipeline:
/// ComponentSpec → Framework Code (TSX, Handlebars, etc.)
pub trait ComponentRenderer {
    /// Renders component specification into target framework code.
    fn render_component(&self, spec: &artx_domain_components::ComponentSpec) -> Result<String>;

    /// File extension for generated output files.
    fn extension(&self) -> &str;

    /// Output subdirectory pattern (e.g., "components", "templates").
    fn output_subdir(&self) -> &str {
        "components"
    }
}

//! Stage renderer for Artx.
//!
//! This adapter implements the `TokenRenderer` port, generating stage layout
//! tokens in CSS format.
//!
//! The renderer delegates to the CSS adapter while handling layout-stage-specific
//! token structure (containers, grid configuration).

use anyhow::Result;

use artx_adapter_render_css::CssRenderer;
use artx_domain_tokens::{ProcessedTokens, TokenNaming};
use artx_port_outbound::{RenderContext, TokenRenderer};

/// Layout stage renderer.
pub struct LayoutStageRenderer {
    format: String,
}

impl LayoutStageRenderer {
    pub fn new(format: impl Into<String>) -> Self {
        Self {
            format: format.into(),
        }
    }
}

impl TokenRenderer for LayoutStageRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        // Layout-stage is CSS/SCSS-only - delegate to CssRenderer
        match self.format.as_str() {
            "css" | "scss" => CssRenderer.render(tokens, naming, context),
            _ => anyhow::bail!("Unsupported format for layout-stage: {}", self.format),
        }
    }

    fn extension(&self) -> &str {
        match self.format.as_str() {
            "css" => "css",
            "scss" => "scss",
            _ => "unknown",
        }
    }

    fn output_subdir(&self) -> &str {
        "css"
    }
}

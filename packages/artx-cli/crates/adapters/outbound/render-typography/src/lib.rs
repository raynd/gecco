//! Typography domain renderer for Artx.
//!
//! This adapter implements the `TokenRenderer` port, generating typography
//! tokens in various output formats (CSS, SCSS, JS).
//!
//! The renderer delegates formatting to domain-agnostic format adapters
//! (CssRenderer, ScssRenderer, JsRenderer) while handling typography-specific
//! token structure.

use anyhow::Result;

use artx_adapter_render_css::CssRenderer;
use artx_adapter_render_js::JsRenderer;
use artx_adapter_render_scss::ScssRenderer;
use artx_domain_tokens::{ProcessedTokens, TokenNaming};
use artx_port_outbound::{RenderContext, TokenRenderer};

/// Typography domain renderer.
///
/// Delegates to format-specific adapters based on the configured output format.
pub struct TypographyRenderer {
    format: String,
}

impl TypographyRenderer {
    pub fn new(format: impl Into<String>) -> Self {
        Self {
            format: format.into(),
        }
    }
}

impl TokenRenderer for TypographyRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        // Typography tokens don't need domain-specific processing
        // Delegate to the appropriate format adapter

        match self.format.as_str() {
            "css" => CssRenderer.render(tokens, naming, context),
            "scss" => ScssRenderer.render(tokens, naming, context),
            "js" => JsRenderer.render(tokens, naming, context),
            _ => anyhow::bail!("Unsupported format for typography: {}", self.format),
        }
    }

    fn extension(&self) -> &str {
        match self.format.as_str() {
            "css" => "css",
            "scss" => "scss",
            "js" => "mjs",
            _ => "unknown",
        }
    }

    fn output_subdir(&self) -> &str {
        match self.format.as_str() {
            "css" | "scss" => "css",
            "js" => "js",
            _ => "unknown",
        }
    }
}

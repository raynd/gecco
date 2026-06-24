//! Renderer port — outbound adapter contract (rendering subtype).
//!
//! Renderer adapters format computed tokens into output formats
//! (CSS, SCSS, JS, JSON, etc.).
//!
//! # Contract
//!
//! - Renderers receive processed tokens and produce formatted strings
//! - Renderers must not perform I/O (file writing is the CLI's job)
//! - Renderers must not modify or recompute token values

use std::collections::HashMap;

use anyhow::Result;

use crate::domain::handler::ProcessedTokens;
use crate::domain::naming::TokenNaming;

/// Context passed to renderers alongside computed tokens.
///
/// Contains configuration that affects output but is not token data.
#[derive(Debug, Clone)]
pub struct RenderContext {
    /// Token prefix (e.g., "ds")
    pub prefix: String,

    /// Token subject/domain (e.g., "type")
    pub subject: String,

    /// Ordered viewport names
    pub viewports: Vec<String>,

    /// Breakpoint values by viewport name
    pub breakpoints: HashMap<String, String>,
}

/// Outbound port for rendering computed tokens.
///
/// Implementations include:
/// - `adapter_css::CssRenderer` — CSS custom properties
/// - `adapter_scss::ScssRenderer` — SCSS variables
/// - `adapter_js::JsRenderer` — ES modules
/// - `adapter_json::JsonRenderer` — Structured JSON
pub trait TokenRenderer {
    /// Renders processed tokens into a formatted string.
    ///
    /// The renderer should not perform I/O; it only transforms data.
    fn render(
        &self,
        tokens: &ProcessedTokens,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String>;

    /// Returns the file extension for the output format (e.g., "css").
    fn extension(&self) -> &str;

    /// Returns the subdirectory name within build output (e.g., "css").
    fn output_subdir(&self) -> &str;
}

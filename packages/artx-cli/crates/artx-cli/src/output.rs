//! Output handling utilities.
//!
//! Shared utilities for selecting renderer adapters and parsing output formats.
//!
//! # Supported Formats
//!
//! | Format | Renderer | Extension |
//! |--------|----------|-----------|
//! | css    | CssRenderer | .css |
//! | scss   | ScssRenderer | .scss |
//! | js     | JsRenderer | .mjs |
//! | json   | JsonRenderer | .json |

use anyhow::{bail, Result};

use artx_core::ports::renderer::TokenRenderer;
use artx_render_css::CssRenderer;
use artx_render_js::JsRenderer;
use artx_render_json::JsonRenderer;
use artx_render_scss::ScssRenderer;

/// Supported output formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Css,
    Scss,
    Js,
    Json,
}

impl OutputFormat {
    /// Parses a format string into an OutputFormat.
    ///
    /// Accepts various aliases:
    /// - css
    /// - scss, sass
    /// - js, javascript, mjs, esm
    /// - json
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "css" => Ok(Self::Css),
            "scss" | "sass" => Ok(Self::Scss),
            "js" | "javascript" | "mjs" | "esm" => Ok(Self::Js),
            "json" => Ok(Self::Json),
            _ => bail!("Unknown format '{}' — supported: css, scss, js, json", s),
        }
    }

    /// Returns all supported format names.
    #[allow(dead_code)]
    pub fn all_names() -> &'static [&'static str] {
        &["css", "scss", "js", "json"]
    }
}

/// Selects a renderer adapter for the given format.
pub fn select_renderer(format: &OutputFormat) -> Box<dyn TokenRenderer> {
    match format {
        OutputFormat::Css => Box::new(CssRenderer),
        OutputFormat::Scss => Box::new(ScssRenderer),
        OutputFormat::Js => Box::new(JsRenderer),
        OutputFormat::Json => Box::new(JsonRenderer),
    }
}

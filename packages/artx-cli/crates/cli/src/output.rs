//! Output handling utilities.
//!
//! Shared utilities for selecting renderer adapters and parsing output formats.
//!
//! # Supported Formats
//!
//! | Format   | Renderer        | Extension       |
//! |----------|-----------------|-----------------|
//! | css      | CssRenderer     | .css            |
//! | scss     | ScssRenderer    | .scss           |
//! | js       | JsRenderer      | .mjs            |
//! | json     | JsonRenderer    | .json           |
//! | manifest | ManifestRenderer| .manifest.json  |
//! | storybook| StorybookRenderer| .stories.tsx   |

use anyhow::{bail, Result};

use artx_core::ports::renderer::TokenRenderer;
use renderer_css::CssRenderer;
use renderer_js::JsRenderer;
use renderer_json::JsonRenderer;
use renderer_manifest::ManifestRenderer;
use renderer_scss::ScssRenderer;
use renderer_storybook::StorybookRenderer;

/// Supported output formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Css,
    Scss,
    Js,
    Json,
    Manifest,
    Storybook,
}

impl OutputFormat {
    /// Parses a format string into an OutputFormat.
    ///
    /// Accepts various aliases:
    /// - css
    /// - scss, sass
    /// - js, javascript, mjs, esm
    /// - json
    /// - manifest
    /// - storybook, stories
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "css" => Ok(Self::Css),
            "scss" | "sass" => Ok(Self::Scss),
            "js" | "javascript" | "mjs" | "esm" => Ok(Self::Js),
            "json" => Ok(Self::Json),
            "manifest" => Ok(Self::Manifest),
            "storybook" | "stories" => Ok(Self::Storybook),
            _ => bail!(
                "Unknown format '{}' — supported: css, scss, js, json, manifest, storybook",
                s
            ),
        }
    }

    /// Returns the canonical config key for this format.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Css => "css",
            Self::Scss => "scss",
            Self::Js => "js",
            Self::Json => "json",
            Self::Manifest => "manifest",
            Self::Storybook => "storybook",
        }
    }
}

/// Selects a renderer adapter for the given format.
pub fn select_renderer(format: &OutputFormat) -> Box<dyn TokenRenderer> {
    match format {
        OutputFormat::Css => Box::new(CssRenderer),
        OutputFormat::Scss => Box::new(ScssRenderer),
        OutputFormat::Js => Box::new(JsRenderer),
        OutputFormat::Json => Box::new(JsonRenderer),
        OutputFormat::Manifest => Box::new(ManifestRenderer),
        OutputFormat::Storybook => Box::new(StorybookRenderer),
    }
}

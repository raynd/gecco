//! Format normalization and output destinations, independent of renderers.

use anyhow::{bail, Result};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug)]
pub enum ArtifactOutput {
    Preview(String),
    Written(PathBuf),
}

#[derive(Debug, Clone)]
pub struct OutputPlan {
    pub directory: PathBuf,
    pub filename: String,
    pub formats: Vec<String>,
    pub paths: HashMap<String, PathBuf>,
}

impl OutputPlan {
    pub fn output_path_for(&self, format: &str, output_subdir: &str, extension: &str) -> PathBuf {
        self.paths.get(format).cloned().unwrap_or_else(|| {
            self.directory
                .join(output_subdir)
                .join(format!("{}.{}", self.filename, extension))
        })
    }
}

/// Supported output formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Css,
    Scss,
    Js,
    Json,
    Manifest,
    Catalog,
    Storybook,
    LayoutStage,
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
    /// - catalog
    /// - storybook, stories
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "css" => Ok(Self::Css),
            "scss" | "sass" => Ok(Self::Scss),
            "js" | "javascript" | "mjs" | "esm" => Ok(Self::Js),
            "json" => Ok(Self::Json),
            "manifest" => Ok(Self::Manifest),
            "catalog" => Ok(Self::Catalog),
            "storybook" | "stories" => Ok(Self::Storybook),
            "layout-stage" => Ok(Self::LayoutStage),
            _ => bail!(
                "Unknown format '{}' — supported: css, scss, js, json, manifest, catalog, storybook, layout-stage",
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
            Self::Catalog => "catalog",
            Self::Storybook => "storybook",
            Self::LayoutStage => "layout-stage",
        }
    }
}

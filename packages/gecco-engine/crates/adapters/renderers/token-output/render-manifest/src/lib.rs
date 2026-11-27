//! Manifest renderer for Gecco.
//!
//! This adapter implements the `TokenRenderer` port, producing versioned,
//! source-agnostic JSON manifests from processed tokens.
//!
//! # What it does
//!
//! Takes `ProcessedTokens` from the token pipeline and serializes them
//! into a structured, self-describing JSON manifest. The manifest is the stable
//! output contract between gecco and any downstream consumer.
//!
//! # Source agnosticism
//!
//! The renderer receives `ProcessedTokens` — it has no awareness of how tokens
//! were originally sourced. Whether tokens came from a DTCG JSON file, a scale
//! generator preset, a future Figma inbound adapter, or any other `TokenSource`
//! implementation, the manifest output is identical in structure.
//!
//! # Consumer agnosticism
//!
//! The manifest is not Storybook-specific. Any tool that can read JSON can
//! consume it: Storybook, Docusaurus, IDE plugins, custom portals, CI checks.

pub mod builder;
pub mod schema;

use anyhow::{Context, Result};
use domain_tokens::{ProcessedTokens, TokenNaming};
use port_outbound::{RenderContext, TokenRenderer};

/// Version of this generator — embedded at compile time.
const GENERATOR_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Manifest renderer.
///
/// Implements [`TokenRenderer`] to produce a rich JSON manifest
/// suitable for documentation, testing, and component library tooling.
pub struct ManifestRenderer {
    format: String,
}

impl ManifestRenderer {
    pub fn new(format: impl Into<String>) -> Self {
        Self {
            format: format.into(),
        }
    }
}

impl TokenRenderer for ManifestRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        let generated_at = chrono::Utc::now().to_rfc3339();

        // Format validation
        match self.format.as_str() {
            "json" => {}
            _ => anyhow::bail!("Unsupported format for manifest: {}", self.format),
        }

        let manifest =
            builder::build_manifest(tokens, naming, context, GENERATOR_VERSION, &generated_at);
        serde_json::to_string_pretty(&manifest).context("Failed to serialize manifest to JSON")
    }

    fn extension(&self) -> &str {
        "manifest.json"
    }

    fn output_subdir(&self) -> &str {
        "manifest"
    }

    fn auxiliary_files(&self) -> Vec<(&'static str, &'static str)> {
        // Ships next to each manifest so its `$schema` reference resolves
        // locally — no dependency on an external URL.
        vec![(
            "manifest.schema.json",
            include_str!("../../../../../../../../schemas/manifest.schema.json"),
        )]
    }
}

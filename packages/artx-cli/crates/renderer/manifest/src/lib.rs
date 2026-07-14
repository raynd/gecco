//! Manifest renderer for Artx.
//!
//! Implements the `TokenRenderer` port to produce a versioned, source-agnostic
//! JSON manifest from processed tokens.
//!
//! # What it does
//!
//! Takes `ProcessedTokens` from the artx-core pipeline and serializes them
//! into a structured, self-describing JSON manifest. The manifest is the stable
//! output contract between artx and any downstream consumer.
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
//!
//! # Output format
//!
//! ```json
//! {
//!   "$schema": "https://artx.dev/schemas/manifest/v1.json",
//!   "version": "1",
//!   "domain": "typography",
//!   "prefix": "ds",
//!   "viewports": [...],
//!   "groups": [
//!     {
//!       "name": "heading",
//!       "tokens": [
//!         {
//!           "name": "h1",
//!           "cssVar": "--ds-type-h1-font-size",
//!           "properties": {
//!             "font-size": {
//!               "cssVar": "--ds-type-h1-font-size",
//!               "values": {
//!                 "vps": { "value": "3.236rem", "px": "51.78px" }
//!               }
//!             }
//!           }
//!         }
//!       ]
//!     }
//!   ]
//! }
//! ```
//!
//! # References
//!
//! - `TokenRenderer` port: [`artx_core::ports::renderer::TokenRenderer`]
//! - WCAG contrast algorithm: <https://www.w3.org/TR/WCAG21/#dfn-contrast-ratio>
//! - serde_json: <https://docs.rs/serde_json/>

pub mod builder;
pub mod schema;
pub mod wcag;

use anyhow::{Context, Result};
use chrono::Utc;

use artx_core::domain::handler::ProcessedTokens;
use artx_core::domain::naming::TokenNaming;
use artx_core::ports::renderer::{RenderContext, TokenRenderer};

use builder::build_manifest;

/// Version of the artx crate — embedded at compile time.
const ARTX_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Manifest renderer.
///
/// Implements [`TokenRenderer`] to produce a rich JSON manifest
/// suitable for documentation, testing, and component library tooling.
///
/// # Example
///
/// ```no_run
/// use renderer_manifest::ManifestRenderer;
/// use artx_core::ports::renderer::TokenRenderer;
/// // renderer is registered in handlers.rs alongside css/scss/js/json renderers
/// ```
pub struct ManifestRenderer;

impl TokenRenderer for ManifestRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        let generated_at = Utc::now().to_rfc3339();
        let manifest = build_manifest(tokens, naming, context, ARTX_VERSION, &generated_at);
        serde_json::to_string_pretty(&manifest)
            .context("Failed to serialize manifest to JSON")
    }

    fn extension(&self) -> &str {
        "manifest.json"
    }

    fn output_subdir(&self) -> &str {
        "manifest"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    use artx_core::domain::handler::ProcessedTokens;
    use artx_core::model::{ResolvedToken, TokenRegistry, TokenType, TokenValue};
    use artx_core::ports::renderer::RenderContext;
    use artx_core::domain::naming::TokenNaming;

    fn make_token(path: &str, value: &str, scope: Option<&str>) -> ResolvedToken {
        ResolvedToken {
            path: path.to_string(),
            name: path.split('.').last().unwrap_or(path).to_string(),
            token_type: TokenType::Dimension,
            value: TokenValue::String(value.to_string()),
            scope: scope.map(String::from),
            description: Some(format!("Token at {}", path)),
        }
    }

    fn make_color_token(path: &str, hex: &str) -> ResolvedToken {
        ResolvedToken {
            path: path.to_string(),
            name: path.split('.').last().unwrap_or(path).to_string(),
            token_type: TokenType::Color,
            value: TokenValue::String(hex.to_string()),
            scope: None,
            description: None,
        }
    }

    fn make_context(viewports: &[&str]) -> RenderContext {
        let mut breakpoints = HashMap::new();
        let widths = ["0px", "320px", "670px", "1020px", "1280px", "1680px"];
        for (i, vp) in viewports.iter().enumerate() {
            breakpoints.insert(vp.to_string(), widths.get(i).unwrap_or(&"0px").to_string());
        }
        RenderContext {
            prefix: "ds".to_string(),
            subject: "type".to_string(),
            viewports: viewports.iter().map(|s| s.to_string()).collect(),
            breakpoints,
            viewport_aliases: HashMap::new(),
        }
    }

    #[test]
    fn manifest_has_required_fields() {
        let mut registry = TokenRegistry::new();
        registry.add(make_token("heading.h1.vps.font-size", "3.236rem", Some("vps")));

        let processed = ProcessedTokens::new("typography", registry);
        let context = make_context(&["vps", "vpm", "vpl"]);
        let naming = TokenNaming::default();
        let renderer = ManifestRenderer;

        let json = renderer.render(&processed, &naming, &context).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();

        assert_eq!(v["version"], "1");
        assert!(v["$schema"].as_str().unwrap().contains("artx.dev"));
        assert!(v["generatedAt"].is_string());
        assert_eq!(v["domain"], "typography");
        assert_eq!(v["prefix"], "ds");
    }

    #[test]
    fn manifest_groups_tokens_correctly() {
        let mut registry = TokenRegistry::new();
        registry.add(make_token("heading.h1.vps.font-size", "3.236rem", Some("vps")));
        registry.add(make_token("heading.h1.vpm.font-size", "4.0rem", Some("vpm")));
        registry.add(make_token("body.default.vps.font-size", "1rem", Some("vps")));

        let processed = ProcessedTokens::new("typography", registry);
        let context = make_context(&["vps", "vpm"]);
        let naming = TokenNaming::default();
        let renderer = ManifestRenderer;

        let json = renderer.render(&processed, &naming, &context).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();

        let groups = v["groups"].as_array().unwrap();
        let group_names: Vec<&str> = groups.iter()
            .map(|g| g["name"].as_str().unwrap())
            .collect();

        assert!(group_names.contains(&"heading"));
        assert!(group_names.contains(&"body"));
    }

    #[test]
    fn manifest_computes_px_for_rem_values() {
        let mut registry = TokenRegistry::new();
        registry.add(make_token("heading.h1.vps.font-size", "1.618rem", Some("vps")));

        let processed = ProcessedTokens::new("typography", registry);
        let context = make_context(&["vps"]);
        let naming = TokenNaming::default();
        let renderer = ManifestRenderer;

        let json = renderer.render(&processed, &naming, &context).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();

        let px = &v["groups"][0]["tokens"][0]["properties"]["font-size"]["values"]["vps"]["px"];
        assert_eq!(px, "25.89px");
    }

    #[test]
    fn manifest_uses_viewport_aliases_in_output_keys() {
        let mut registry = TokenRegistry::new();
        registry.add(make_token("heading.h1.sm.font-size", "1rem", Some("sm")));

        let processed = ProcessedTokens::new("typography", registry);
        let mut context = make_context(&["sm"]);
        context
            .viewport_aliases
            .insert("sm".to_string(), "bp-sm".to_string());
        let naming = TokenNaming::default();
        let renderer = ManifestRenderer;

        let json = renderer.render(&processed, &naming, &context).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();

        assert_eq!(v["viewports"][0]["name"], "bp-sm");
        assert!(v["groups"][0]["tokens"][0]["properties"]["font-size"]["values"]["bp-sm"].is_object());
    }

    #[test]
    fn manifest_computes_wcag_for_color_tokens() {
        let mut registry = TokenRegistry::new();
        registry.add(make_color_token("palette.ink.value", "#0a0a14"));

        let processed = ProcessedTokens::new("colors", registry);
        let mut context = make_context(&[]);
        context.subject = "color".to_string();
        let naming = TokenNaming::default();
        let renderer = ManifestRenderer;

        let json = renderer.render(&processed, &naming, &context).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();

        // Dark color — should have high contrast on white
        let wcag = &v["groups"][0]["tokens"][0]["wcag"];
        assert!(wcag["contrastOnWhite"].as_f64().unwrap() > 15.0);
        assert_eq!(wcag["aaNormalOnWhite"], true);
        assert_eq!(wcag["aaaNormalOnWhite"], true);
    }

    #[test]
    fn extension_and_subdir() {
        let r = ManifestRenderer;
        assert_eq!(r.extension(), "manifest.json");
        assert_eq!(r.output_subdir(), "manifest");
    }
}

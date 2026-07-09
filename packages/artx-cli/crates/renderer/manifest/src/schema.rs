//! Manifest schema — versioned, source-agnostic token manifest.
//!
//! This schema is the stable output contract between artx and any downstream
//! consumer (Storybook, Docusaurus, IDE plugins, custom portals, etc.).
//!
//! # Design principles
//!
//! - **Source-agnostic**: produced from `ProcessedTokens`, which carries no
//!   knowledge of the original source format (DTCG file, Figma API, generator
//!   preset, or any future `TokenSource` implementation).
//! - **Consumer-agnostic**: not Storybook-specific. Any tool that can read JSON
//!   can consume the manifest.
//! - **Versioned**: the `version` field enables forward-compatible schema evolution.
//! - **Self-describing**: every token carries its CSS variable name, description,
//!   and pre-computed convenience values (e.g., px equivalents, WCAG ratios).
//!
//! # References
//!
//! - serde: <https://serde.rs/>
//! - serde_json: <https://docs.rs/serde_json/>
//! - W3C DTCG: <https://www.designtokens.org/>
//! - WCAG contrast algorithm: <https://www.w3.org/TR/WCAG21/#dfn-contrast-ratio>

use std::collections::BTreeMap;

use serde::Serialize;

/// Top-level versioned manifest envelope.
///
/// One manifest is produced per domain (typography, colors, spacing, …).
/// Consumers can load individual domain manifests or merge them as needed.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    /// JSON schema URI for validation.
    #[serde(rename = "$schema")]
    pub schema: String,

    /// Manifest schema version. Increment on breaking changes.
    pub version: String,

    /// ISO 8601 timestamp of when this manifest was generated.
    pub generated_at: String,

    /// The artx version that produced this manifest.
    pub artx_version: String,

    /// Domain this manifest covers (e.g., "typography", "colors", "spacing").
    pub domain: String,

    /// Token prefix (e.g., "ds").
    pub prefix: String,

    /// Subject — short domain label used in CSS var names (e.g., "type").
    pub subject: String,

    /// Scale metadata — present for domains that use a modular scale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<ManifestScale>,

    /// Ordered viewport definitions with breakpoint values.
    pub viewports: Vec<ManifestViewport>,

    /// Token groups within this domain.
    pub groups: Vec<ManifestGroup>,
}

/// Modular scale metadata.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestScale {
    /// Human-readable scale name (e.g., "golden-ratio", "major-third").
    pub name: String,
    /// Scale ratio (e.g., 1.618 for golden ratio).
    pub ratio: f64,
    /// Base value string (e.g., "1rem").
    pub base: String,
    /// Base unit (e.g., "rem").
    pub base_unit: String,
}

/// Viewport definition with min-width breakpoint.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestViewport {
    /// Viewport name as configured (e.g., "vps", "vpm").
    pub name: String,
    /// CSS min-width value (e.g., "320px"). "0px" for the smallest viewport.
    pub min_width: String,
}

/// A named group of tokens within a domain.
///
/// Groups correspond to the first path segment of tokens
/// (e.g., tokens at path `heading.h1.*` belong to group `heading`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestGroup {
    /// Group name (e.g., "heading", "body", "ui").
    pub name: String,
    /// Tokens in this group.
    pub tokens: Vec<ManifestToken>,
}

/// A single design token with all its property values.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestToken {
    /// Token name (e.g., "h1", "body", "sm").
    pub name: String,

    /// Human-readable description from the DTCG `$description` field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Scale step index — present for tokens derived from a modular scale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<i32>,

    /// The CSS working variable name (responsive, no viewport suffix).
    /// e.g., `"--ds-type-h1-font-size"`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub css_var: Option<String>,

    /// Per-property definitions. Keys are CSS property names.
    /// BTreeMap ensures stable key order in JSON output.
    pub properties: BTreeMap<String, ManifestProperty>,

    /// WCAG contrast data — present for color tokens only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wcag: Option<ManifestWcag>,
}

/// Per-property definition with viewport-scoped values.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestProperty {
    /// CSS variable name for the working (responsive) token, if one exists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub css_var: Option<String>,

    /// Values keyed by viewport name. Missing viewports inherit from the
    /// previous viewport in `viewports` order (mobile-first cascade).
    /// BTreeMap ensures stable key order in JSON output.
    pub values: BTreeMap<String, ManifestValue>,
}

/// A single token value at a specific viewport.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestValue {
    /// The token value string (e.g., "1.618rem", "#25408F", "16px").
    pub value: String,

    /// Pre-computed pixel equivalent (e.g., "25.89px").
    /// `null` for unitless values (line-height, font-weight) or non-dimension types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub px: Option<String>,
}

/// WCAG 2.1 contrast data for a color token.
///
/// Contrast ratios computed against pure white (#ffffff) and pure black (#000000).
///
/// # References
///
/// - WCAG 2.1 §1.4.3 Contrast (Minimum): <https://www.w3.org/TR/WCAG21/#contrast-minimum>
/// - Relative luminance formula: <https://www.w3.org/TR/WCAG21/#dfn-relative-luminance>
/// - Contrast ratio formula: (L1 + 0.05) / (L2 + 0.05)
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestWcag {
    /// Contrast ratio against #000000 (black).
    pub contrast_on_black: f64,
    /// Contrast ratio against #ffffff (white).
    pub contrast_on_white: f64,
    /// Passes WCAG AA for normal text (≥4.5:1) on black.
    pub aa_normal_on_black: bool,
    /// Passes WCAG AA for large text (≥3.0:1) on black.
    pub aa_large_on_black: bool,
    /// Passes WCAG AAA for normal text (≥7.0:1) on black.
    pub aaa_normal_on_black: bool,
    /// Passes WCAG AA for normal text (≥4.5:1) on white.
    pub aa_normal_on_white: bool,
    /// Passes WCAG AA for large text (≥3.0:1) on white.
    pub aa_large_on_white: bool,
    /// Passes WCAG AAA for normal text (≥7.0:1) on white.
    pub aaa_normal_on_white: bool,
}

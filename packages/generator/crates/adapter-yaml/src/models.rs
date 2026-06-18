//! DTCG-compliant YAML model definitions.
//!
//! These structs parse the W3C Design Tokens Community Group format,
//! with vendor extensions under `$extensions.ds` for computation config.

use serde::Deserialize;
use std::collections::HashMap;

/// DTCG-compliant root structure
#[derive(Debug, Deserialize)]
pub struct DtcgConfig {
    #[serde(rename = "$schema")]
    #[allow(dead_code)]
    pub schema: Option<String>,

    #[serde(rename = "$type")]
    #[allow(dead_code)]
    pub root_type: Option<String>,

    #[serde(rename = "$description")]
    #[allow(dead_code)]
    pub description: Option<String>,

    #[allow(dead_code)]
    pub font: Option<FontTokens>,

    /// Breakpoints can be inline (legacy) or loaded from separate file
    pub breakpoint: Option<HashMap<String, BreakpointToken>>,
    pub typography: TypographyGroup,
}

/// Standalone breakpoints config file structure
#[derive(Debug, Deserialize)]
pub struct BreakpointsConfig {
    #[serde(rename = "$schema")]
    #[allow(dead_code)]
    pub schema: Option<String>,

    #[serde(rename = "$type")]
    #[allow(dead_code)]
    pub root_type: Option<String>,

    #[serde(rename = "$description")]
    #[allow(dead_code)]
    pub description: Option<String>,

    pub breakpoint: HashMap<String, BreakpointToken>,
}

/// Standalone scales config file structure
#[derive(Debug, Deserialize)]
pub struct ScalesConfig {
    #[serde(rename = "$schema")]
    #[allow(dead_code)]
    pub schema: Option<String>,

    #[serde(rename = "$type")]
    #[allow(dead_code)]
    pub root_type: Option<String>,

    #[serde(rename = "$description")]
    #[allow(dead_code)]
    pub description: Option<String>,

    pub scale: HashMap<String, ScaleToken>,
}

/// Individual scale token (preset definition)
#[derive(Debug, Deserialize)]
pub struct ScaleToken {
    #[serde(rename = "$type")]
    #[allow(dead_code)]
    pub token_type: Option<String>,

    #[serde(rename = "$value")]
    pub value: f64,

    #[serde(rename = "$description")]
    #[allow(dead_code)]
    pub description: Option<String>,
}

/// Font family tokens (for future use in output)
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct FontTokens {
    pub family: Option<HashMap<String, FontFamilyToken>>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct FontFamilyToken {
    #[serde(rename = "$type")]
    pub token_type: String,
    #[serde(rename = "$value")]
    pub value: FontFamilyValue,
    #[serde(rename = "$description")]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
#[allow(dead_code)]
pub enum FontFamilyValue {
    Single(String),
    Multiple(Vec<String>),
}

/// Breakpoint tokens
#[derive(Debug, Deserialize)]
pub struct BreakpointToken {
    #[serde(rename = "$type")]
    #[allow(dead_code)]
    pub token_type: String,

    #[serde(rename = "$value")]
    pub value: String,

    #[serde(rename = "$description")]
    #[allow(dead_code)]
    pub description: Option<String>,
}

/// Typography group with computation extensions
#[derive(Debug, Deserialize)]
pub struct TypographyGroup {
    #[serde(rename = "$type")]
    #[allow(dead_code)]
    pub group_type: Option<String>,

    #[serde(rename = "$description")]
    #[allow(dead_code)]
    pub description: Option<String>,

    #[serde(rename = "$extensions")]
    pub extensions: Option<TypographyExtensions>,

    /// Flatten to capture all typography tokens dynamically
    #[serde(flatten)]
    pub tokens: HashMap<String, TypographyToken>,
}

/// Typography extensions (vendor-specific computation config)
#[derive(Debug, Deserialize)]
pub struct TypographyExtensions {
    pub ds: Option<DsExtensions>,
}

#[derive(Debug, Deserialize)]
pub struct DsExtensions {
    /// Scale preset name (e.g., "major-third") — defines relationship between steps
    pub scale: Option<String>,
    pub base: Option<BaseConfig>,
}

#[derive(Debug, Deserialize)]
pub struct BaseConfig {
    #[serde(rename = "fontSize")]
    pub font_size: String,
}

/// Individual typography token
#[derive(Debug, Deserialize)]
pub struct TypographyToken {
    #[serde(rename = "$type")]
    #[allow(dead_code)]
    pub token_type: Option<String>,

    #[serde(rename = "$description")]
    #[allow(dead_code)]
    pub description: Option<String>,

    #[serde(rename = "$extensions")]
    pub extensions: Option<TokenExtensions>,

    #[serde(rename = "$value")]
    #[allow(dead_code)]
    pub value: Option<TypographyValue>,
}

#[derive(Debug, Deserialize)]
pub struct TokenExtensions {
    pub ds: Option<TokenDsExtensions>,
}

#[derive(Debug, Deserialize)]
pub struct TokenDsExtensions {
    pub group: Option<String>,
    pub step: Option<i32>,
    /// Per-viewport responsive multipliers (1.0 = no change from computed)
    pub responsive: Option<HashMap<String, f64>>,
    /// Per-viewport line heights
    #[serde(rename = "lineHeight")]
    pub line_height: Option<HashMap<String, f64>>,
}

/// Typography value (DTCG spec structure)
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct TypographyValue {
    #[serde(rename = "fontFamily")]
    pub font_family: Option<String>,

    #[serde(rename = "fontSize")]
    pub font_size: Option<FontSizeValue>,

    #[serde(rename = "fontWeight")]
    pub font_weight: Option<FontWeightValue>,

    #[serde(rename = "letterSpacing")]
    pub letter_spacing: Option<String>,

    #[serde(rename = "lineHeight")]
    pub line_height: Option<LineHeightValue>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
#[allow(dead_code)]
pub enum FontSizeValue {
    Dimension(String),
    Computed(String), // "@computed"
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
#[allow(dead_code)]
pub enum FontWeightValue {
    Number(u16),
    String(String),
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
#[allow(dead_code)]
pub enum LineHeightValue {
    Number(f64),
    Computed(String), // "@computed"
}

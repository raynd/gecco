//! DTCG-compliant YAML model definitions.
//!
//! These structs parse the W3C Design Tokens Community Group format,
//! with vendor extensions under `$extensions.ds` for computation config.
//!
//! Supports both string dimension values (legacy) and DTCG object format:
//! - Legacy: `$value: "576px"`
//! - DTCG: `$value: { value: 576, unit: "px" }`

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
    pub token_type: Option<String>,

    #[serde(rename = "$value")]
    pub value: DimensionValue,

    #[serde(rename = "$description")]
    #[allow(dead_code)]
    pub description: Option<String>,
}

/// DTCG-compliant dimension value.
/// Supports both string format (legacy) and object format (DTCG spec).
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum DimensionValue {
    /// DTCG object format: `{ value: 576, unit: "px" }`
    Object(DimensionObject),
    /// Legacy string format: `"576px"`
    String(String),
}

/// DTCG dimension object with separate value and unit
#[derive(Debug, Deserialize)]
pub struct DimensionObject {
    pub value: f64,
    pub unit: String,
}

impl DimensionValue {
    /// Converts the dimension to a string representation (e.g., "576px")
    pub fn to_string_value(&self) -> String {
        match self {
            DimensionValue::Object(obj) => format!("{}{}", obj.value, obj.unit),
            DimensionValue::String(s) => s.clone(),
        }
    }

    /// Parses the dimension and returns (value, unit)
    #[allow(dead_code)] // Used in tests; will be needed for future domains
    pub fn parse(&self) -> Option<(f64, String)> {
        match self {
            DimensionValue::Object(obj) => Some((obj.value, obj.unit.clone())),
            DimensionValue::String(s) => {
                // Parse string like "576px" or "1.5rem"
                let s = s.trim();
                if let Some(pos) = s.find(|c: char| c.is_alphabetic()) {
                    let (num_str, unit) = s.split_at(pos);
                    if let Ok(value) = num_str.parse::<f64>() {
                        return Some((value, unit.to_string()));
                    }
                }
                None
            }
        }
    }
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
    pub font_size: Option<DimensionValue>,

    #[serde(rename = "fontWeight")]
    pub font_weight: Option<FontWeightValue>,

    #[serde(rename = "letterSpacing")]
    pub letter_spacing: Option<DimensionValue>,

    #[serde(rename = "lineHeight")]
    pub line_height: Option<LineHeightValue>,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dimension_value_parses_dtcg_object() {
        let yaml = r#"
            value: 576
            unit: px
        "#;
        let obj: DimensionObject = serde_yaml::from_str(yaml).unwrap();
        let dim = DimensionValue::Object(obj);

        assert_eq!(dim.to_string_value(), "576px");
        assert_eq!(dim.parse(), Some((576.0, "px".to_string())));
    }

    #[test]
    fn dimension_value_parses_legacy_string() {
        let dim = DimensionValue::String("768px".to_string());

        assert_eq!(dim.to_string_value(), "768px");
        assert_eq!(dim.parse(), Some((768.0, "px".to_string())));
    }

    #[test]
    fn dimension_value_parses_rem() {
        let dim = DimensionValue::String("1.5rem".to_string());

        assert_eq!(dim.to_string_value(), "1.5rem");
        assert_eq!(dim.parse(), Some((1.5, "rem".to_string())));
    }

    #[test]
    fn breakpoint_token_parses_dtcg_format() {
        let yaml = r#"
            $type: dimension
            $value:
              value: 640
              unit: px
            $description: "Mobile landscape"
        "#;
        let token: BreakpointToken = serde_yaml::from_str(yaml).unwrap();

        assert_eq!(token.value.to_string_value(), "640px");
    }

    #[test]
    fn breakpoint_token_parses_legacy_format() {
        let yaml = r#"
            $type: dimension
            $value: "768px"
            $description: "Tablet portrait"
        "#;
        let token: BreakpointToken = serde_yaml::from_str(yaml).unwrap();

        assert_eq!(token.value.to_string_value(), "768px");
    }
}

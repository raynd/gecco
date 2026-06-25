//! JSON parser for DTCG token files.

use anyhow::{Context, Result};
use artx_core::model::{
    DimensionValue, FontFamilyValue, FontWeightValue, ResolvedToken, TokenRegistry, TokenType,
    TokenValue, TypographyValue,
};
use serde_json::Value;

/// Parse a JSON string into a token batch.
pub fn parse(content: &str) -> Result<TokenRegistry> {
    let json: Value = serde_json::from_str(content)
        .context("Failed to parse JSON — invalid syntax or encoding")?;

    let mut batch = TokenRegistry::new();
    let mut tokens = Vec::new();

    // Flatten the token hierarchy and resolve values
    flatten_tokens(&json, "", &mut tokens);

    batch.tokens = tokens;
    Ok(batch)
}

/// Recursively flatten token hierarchy into a flat list.
///
/// Traverses the JSON tree, extracting tokens and building their full paths.
fn flatten_tokens(value: &Value, path: &str, tokens: &mut Vec<ResolvedToken>) {
    match value {
        Value::Object(map) => {
            // If this object has $value, it's a token
            if map.contains_key("$value") {
                if let Some(token) = parse_token(path, value) {
                    tokens.push(token);
                    return;  // Don't recurse into children of a complete token
                }
            }

            // Otherwise, recurse into children
            for (key, val) in map.iter() {
                if !key.starts_with('$') {
                    let child_path = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{}.{}", path, key)
                    };
                    flatten_tokens(val, &child_path, tokens);
                }
            }
        }
        Value::Array(_) => {
            // Arrays at top level are not standard DTCG tokens
        }
        _ => {
            // Scalars are not tokens at top level
        }
    }
}

/// Parse a single token object.
fn parse_token(path: &str, value: &Value) -> Option<ResolvedToken> {
    let obj = value.as_object()?;

    let token_type = obj
        .get("$type")
        .and_then(|v| v.as_str())
        .and_then(parse_token_type)?;

    let token_value = obj.get("$value").cloned().unwrap_or(Value::Null);
    let value = convert_token_value(&token_value, token_type)?;

    let description = obj
        .get("$description")
        .and_then(|v| v.as_str())
        .map(String::from);

    let name = path.split('.').next_back().unwrap_or("").to_string();

    Some(ResolvedToken {
        path: path.to_string(),
        name,
        token_type,
        value,
        scope: None,  // Populated from extensions in resolver phase
        description,
    })
}

/// Parse token type from string.
fn parse_token_type(s: &str) -> Option<TokenType> {
    Some(match s {
        "color" => TokenType::Color,
        "dimension" => TokenType::Dimension,
        "fontFamily" => TokenType::FontFamily,
        "fontWeight" => TokenType::FontWeight,
        "duration" => TokenType::Duration,
        "cubicBezier" => TokenType::CubicBezier,
        "number" => TokenType::Number,
        "typography" => TokenType::Typography,
        "shadow" => TokenType::Shadow,
        "border" => TokenType::Border,
        "transition" => TokenType::Transition,
        "gradient" => TokenType::Gradient,
        "strokeStyle" => TokenType::StrokeStyle,
        _ => return None,
    })
}

/// Convert a JSON value to a TokenValue.
fn convert_token_value(value: &Value, token_type: TokenType) -> Option<TokenValue> {
    match token_type {
        TokenType::Number => {
            value.as_f64().map(TokenValue::Number)
        }
        TokenType::Dimension => parse_dimension_value(value).map(TokenValue::Dimension),
        TokenType::FontFamily => parse_font_family_value(value).map(TokenValue::FontFamily),
        TokenType::Typography => parse_typography_value(value).map(TokenValue::Typography),
        TokenType::Color => {
            // For now, just convert to string (will be expanded)
            value.as_str().map(|s| TokenValue::String(s.to_string()))
        }
        _ => {
            // For other types, use YAML-style serialization so complex values
            // keep the same shape as the existing YAML parser path.
            serde_yaml::to_string(value).ok().map(TokenValue::String)
        }
    }
}

fn parse_dimension_value(value: &Value) -> Option<DimensionValue> {
    match value {
        Value::Object(map) => Some(DimensionValue {
            value: map.get("value")?.as_f64()?,
            unit: map.get("unit")?.as_str()?.to_string(),
        }),
        Value::String(s) => {
            let split_idx = s.find(|c: char| c.is_alphabetic())?;
            let (number, unit) = s.split_at(split_idx);
            Some(DimensionValue {
                value: number.parse().ok()?,
                unit: unit.to_string(),
            })
        }
        _ => None,
    }
}

fn parse_font_family_value(value: &Value) -> Option<FontFamilyValue> {
    match value {
        Value::Array(items) => {
            let families = items
                .iter()
                .map(|item| item.as_str().map(|s| s.to_string()))
                .collect::<Option<Vec<_>>>()?;
            Some(FontFamilyValue::Multiple(families))
        }
        Value::String(s) => Some(FontFamilyValue::Single(s.to_string())),
        _ => None,
    }
}

fn parse_typography_value(value: &Value) -> Option<TypographyValue> {
    let map = value.as_object()?;

    let font_family = map
        .get("fontFamily")
        .and_then(parse_font_family_value);
    let font_size = map.get("fontSize").and_then(parse_dimension_value);
    let font_weight = map.get("fontWeight").and_then(|value| match value {
        Value::Number(number) => number
            .as_u64()
            .and_then(|weight| u16::try_from(weight).ok())
            .map(FontWeightValue::Number),
        Value::String(s) => Some(FontWeightValue::Named(s.clone())),
        _ => None,
    });
    let letter_spacing = map.get("letterSpacing").and_then(parse_dimension_value);
    let line_height = map.get("lineHeight").and_then(|value| value.as_f64());

    Some(TypographyValue {
        font_family,
        font_size,
        font_weight,
        letter_spacing,
        line_height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_color() {
        // DTCG structure: each token has its own $type
        let json = r#"{"primary":{"$type":"color","$value":"blue"}}"#;

        let batch = parse(json);
        assert!(batch.is_ok());
        let batch = batch.unwrap();
        assert_eq!(batch.tokens.len(), 1);
        assert_eq!(batch.tokens[0].path, "primary");
        assert_eq!(batch.tokens[0].name, "primary");
    }

    #[test]
    fn test_parse_nested_tokens() {
        // Multiple tokens at same level
        let json = r#"{"primary":{"$type":"color","$value":"blue"},"secondary":{"$type":"color","$value":"purple"}}"#;

        let batch = parse(json);
        assert!(batch.is_ok());
        let batch = batch.unwrap();
        assert_eq!(batch.tokens.len(), 2);
        assert!(batch.tokens.iter().any(|t| t.path == "primary"));
        assert!(batch.tokens.iter().any(|t| t.path == "secondary"));
    }
}

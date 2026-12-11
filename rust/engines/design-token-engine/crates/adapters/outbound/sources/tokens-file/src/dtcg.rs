//! DTCG tree traversal and typed decoding shared by both input syntaxes.

use anyhow::{bail, Result};
use domain_tokens::ast::{
    BorderValue, CubicBezierValue, DimensionValue, DurationValue, FontFamilyValue, FontWeightValue,
    GradientStop, GradientValue, ResolvedToken, ShadowValue, StrokeStyleValue, TokenRegistry,
    TokenType, TokenValue, TransitionValue, TypographyValue,
};
use serde_yaml::Value;

pub(super) fn decode(tree: &Value) -> Result<TokenRegistry> {
    let mut batch = TokenRegistry::new();
    flatten_tokens(tree, "", &mut batch.tokens)?;
    Ok(batch)
}

/// Recursively flatten token hierarchy into a flat list.
fn flatten_tokens(value: &Value, path: &str, tokens: &mut Vec<ResolvedToken>) -> Result<()> {
    match value {
        Value::Mapping(map) => {
            // If this object has $value, it's a token
            if let Some(raw) = map.get("$value") {
                if let Some(token) = parse_token(path, map, raw)? {
                    tokens.push(token);
                    return Ok(()); // Don't recurse into children of a complete token
                }
            }

            // Otherwise, recurse into children
            for (key, val) in map.iter() {
                if let Value::String(key_str) = key {
                    if !key_str.starts_with('$') {
                        let child_path = if path.is_empty() {
                            key_str.clone()
                        } else {
                            format!("{}.{}", path, key_str)
                        };
                        flatten_tokens(val, &child_path, tokens)?;
                    }
                }
            }
        }
        Value::Sequence(_) => {
            // Sequences at top level are not standard tokens
        }
        _ => {
            // Scalars are not tokens at top level
        }
    }
    Ok(())
}

/// Parse a single token object.
///
/// Returns `Ok(None)` when the node is not a recognizable token (so the caller
/// recurses into children). Returns `Err` when the node is a recognized strict
/// token type but its `$value` is malformed (e.g. a DTCG dimension given in the
/// non-compliant object `{value, unit}` form).
fn parse_token(
    path: &str,
    map: &serde_yaml::Mapping,
    token_value: &Value,
) -> Result<Option<ResolvedToken>> {
    let token_type = match map
        .get("$type")
        .and_then(|v| v.as_str())
        .and_then(parse_token_type)
    {
        Some(t) => t,
        None => return Ok(None),
    };

    let value = match convert_token_value(token_value, token_type) {
        Some(v) => v,
        None => {
            // DTCG aliases ("{group.token}") are resolved later; keep them as
            // strings so the resolver can substitute the referenced value.
            if let Some(reference) = token_value.as_str().filter(|s| is_reference(s)) {
                TokenValue::String(reference.to_string())
            } else if matches!(token_type, TokenType::Dimension | TokenType::Number) {
                // Strict scalar types must fail loudly rather than silently drop.
                bail!(
                    "Invalid $value for token '{}': {:?} tokens require a DTCG scalar \
                     (dimensions must be strings like \"1rem\"; the object {{value, unit}} \
                     form is not DTCG-compliant)",
                    path,
                    token_type
                );
            } else {
                return Ok(None);
            }
        }
    };

    let description = map
        .get("$description")
        .and_then(|v| v.as_str())
        .map(String::from);

    let name = path.split('.').next_back().unwrap_or("").to_string();

    Ok(Some(ResolvedToken {
        path: path.to_string(),
        name,
        token_type,
        value,
        scope: None,
        description,
    }))
}

/// Returns true when a string is a DTCG alias reference, e.g. `{font.family.sans}`.
fn is_reference(s: &str) -> bool {
    s.starts_with('{') && s.ends_with('}') && s.len() > 2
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

/// Convert a DTCG value to a TokenValue.
fn convert_token_value(value: &Value, token_type: TokenType) -> Option<TokenValue> {
    match token_type {
        TokenType::Number => value.as_f64().map(TokenValue::Number),
        TokenType::Dimension => parse_dimension_value(value).map(TokenValue::Dimension),
        TokenType::FontFamily => parse_font_family_value(value).map(TokenValue::FontFamily),
        TokenType::Typography => parse_typography_value(value).map(TokenValue::Typography),
        TokenType::FontWeight => parse_font_weight_value(value).map(TokenValue::FontWeight),
        TokenType::Duration => parse_duration_value(value).map(TokenValue::Duration),
        TokenType::Transition => parse_transition_value(value).map(TokenValue::Transition),
        TokenType::CubicBezier => parse_cubic_bezier_value(value).map(TokenValue::CubicBezier),
        TokenType::Color => value.as_str().map(|s| TokenValue::String(s.to_string())),
        TokenType::Shadow => parse_shadow_value(value).map(TokenValue::Shadow),
        TokenType::Border => parse_border_value(value).map(TokenValue::Border),
        TokenType::Gradient => parse_gradient_value(value).map(TokenValue::Gradient),
        TokenType::StrokeStyle => parse_stroke_style_value(value).map(TokenValue::StrokeStyle),
    }
}

fn parse_dimension_value(value: &Value) -> Option<DimensionValue> {
    let s = value.as_str()?;
    parse_dimension_string(s)
}

fn parse_dimension_string(s: &str) -> Option<DimensionValue> {
    let split_idx = s.find(|c: char| c.is_alphabetic() || c == '%')?;
    let (number, unit) = s.split_at(split_idx);
    if unit.is_empty() {
        return None;
    }
    Some(DimensionValue {
        value: number.parse().ok()?,
        unit: unit.to_string(),
    })
}

fn parse_font_family_value(value: &Value) -> Option<FontFamilyValue> {
    match value {
        Value::Sequence(items) => {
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
    let map = value.as_mapping()?;

    let font_family = map.get("fontFamily").and_then(parse_font_family_value);
    let font_size = map.get("fontSize").and_then(parse_dimension_value);
    let font_weight = map.get("fontWeight").and_then(parse_font_weight_value);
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

fn parse_font_weight_value(value: &Value) -> Option<FontWeightValue> {
    match value {
        Value::Number(number) => number
            .as_u64()
            .and_then(|weight| u16::try_from(weight).ok())
            .map(FontWeightValue::Number),
        Value::String(s) => Some(FontWeightValue::Named(s.clone())),
        _ => None,
    }
}

fn parse_duration_value(value: &Value) -> Option<DurationValue> {
    // DTCG scalar form: "120ms", "1.5s"
    if let Some(s) = value.as_str() {
        return parse_duration_string(s);
    }
    // Object form: {value, unit}
    let map = value.as_mapping()?;
    let val = map.get("value")?.as_f64()?;
    let unit = map.get("unit")?.as_str()?.to_string();
    Some(DurationValue { value: val, unit })
}

fn parse_duration_string(s: &str) -> Option<DurationValue> {
    let split_idx = s.find(|c: char| c.is_alphabetic())?;
    let (number, unit) = s.split_at(split_idx);
    if unit.is_empty() {
        return None;
    }
    Some(DurationValue {
        value: number.parse().ok()?,
        unit: unit.to_string(),
    })
}

fn parse_transition_value(value: &Value) -> Option<TransitionValue> {
    let map = value.as_mapping()?;

    // duration can be a string or object
    let duration = parse_duration_value(map.get("duration")?)?;
    let delay = map.get("delay").and_then(parse_duration_value);

    // timing_function is a string (e.g. "ease", "linear", or cubic-bezier(...))
    let timing_function = map
        .get("timingFunction")
        .or_else(|| map.get("easing"))
        .and_then(|v| v.as_str())
        .map(String::from)?;

    Some(TransitionValue {
        duration,
        delay,
        timing_function,
    })
}

fn parse_cubic_bezier_value(value: &Value) -> Option<CubicBezierValue> {
    let arr = value.as_sequence()?;
    if arr.len() != 4 {
        return None;
    }
    let coords: [f64; 4] = arr.iter().map(|v| v.as_f64()).collect::<Option<Vec<_>>>()?[..]
        .try_into()
        .ok()?;
    Some(CubicBezierValue(coords))
}

fn parse_shadow_value(value: &Value) -> Option<ShadowValue> {
    let map = value.as_mapping()?;

    let color = map.get("color").and_then(|v| v.as_str())?.to_string();
    let offset_x = map
        .get("offsetX")
        .or_else(|| map.get("offset_x"))
        .and_then(|v| parse_dimension_value(v))?;
    let offset_y = map
        .get("offsetY")
        .or_else(|| map.get("offset_y"))
        .and_then(|v| parse_dimension_value(v))?;
    let blur = map.get("blur").and_then(|v| parse_dimension_value(v))?;
    let spread = map.get("spread").and_then(|v| {
        if v.is_null() {
            None
        } else {
            parse_dimension_value(v)
        }
    });

    Some(ShadowValue {
        color,
        offset_x,
        offset_y,
        blur,
        spread,
    })
}

fn parse_border_value(value: &Value) -> Option<BorderValue> {
    let map = value.as_mapping()?;

    let color = map.get("color").and_then(|v| v.as_str())?.to_string();
    let width = map.get("width").and_then(|v| parse_dimension_value(v))?;
    let style = map.get("style").and_then(|v| v.as_str())?;

    Some(BorderValue {
        color,
        width,
        style: style.to_string(),
    })
}

fn parse_gradient_value(value: &Value) -> Option<GradientValue> {
    let map = value.as_mapping()?;

    let stops: Vec<GradientStop> = map
        .get("stops")?
        .as_sequence()?
        .iter()
        .map(|stop| {
            let map = stop.as_mapping()?;
            let color = map.get("color")?.as_str()?.to_string();
            let position = map.get("position")?.as_f64()?;
            Some(GradientStop { color, position })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(GradientValue { stops })
}

fn parse_stroke_style_value(value: &Value) -> Option<StrokeStyleValue> {
    // String form (e.g. "solid", "dashed")
    if let Some(s) = value.as_str() {
        return Some(StrokeStyleValue::String(s.to_string()));
    }

    // Object form with dash_array and line_cap
    let map = value.as_mapping()?;
    let dash_array = match map.get("dashArray") {
        Some(v) => {
            let arr = v.as_sequence()?;
            Some(
                arr.iter()
                    .map(|item| item.as_f64())
                    .collect::<Option<Vec<_>>>()?,
            )
        }
        None => None,
    };
    let line_cap = map
        .get("lineCap")
        .and_then(|v| v.as_str())
        .map(String::from);

    Some(StrokeStyleValue::Object {
        dash_array,
        line_cap,
    })
}

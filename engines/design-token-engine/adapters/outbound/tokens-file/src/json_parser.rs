//! JSON parser for DTCG token files.

use anyhow::{bail, Context, Result};
use domain_tokens::ast::{
    BorderValue, CubicBezierValue, DimensionValue, DurationValue, FontFamilyValue, FontWeightValue,
    GradientStop, GradientValue, ResolvedToken, ShadowValue, StrokeStyleValue, TokenRegistry,
    TokenType, TokenValue, TransitionValue, TypographyValue,
};
use serde_json::Value;

/// Parse a JSON string into a token batch.
pub fn parse(content: &str) -> Result<TokenRegistry> {
    let json: Value = serde_json::from_str(content)
        .context("Failed to parse JSON — invalid syntax or encoding")?;

    let mut batch = TokenRegistry::new();
    let mut tokens = Vec::new();

    // Flatten the token hierarchy and resolve values
    flatten_tokens(&json, "", &mut tokens)?;

    batch.tokens = tokens;
    Ok(batch)
}

/// Recursively flatten token hierarchy into a flat list.
///
/// Traverses the JSON tree, extracting tokens and building their full paths.
fn flatten_tokens(value: &Value, path: &str, tokens: &mut Vec<ResolvedToken>) -> Result<()> {
    match value {
        Value::Object(map) => {
            // If this object has $value, it's a token
            if map.contains_key("$value") {
                if let Some(token) = parse_token(path, value)? {
                    tokens.push(token);
                    return Ok(()); // Don't recurse into children of a complete token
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
                    flatten_tokens(val, &child_path, tokens)?;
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
    Ok(())
}

/// Parse a single token object.
///
/// Returns `Ok(None)` when the node is not a recognizable token (so the caller
/// recurses into children). Returns `Err` when the node is a recognized strict
/// token type but its `$value` is malformed (e.g. a DTCG dimension given in the
/// non-compliant object `{value, unit}` form).
fn parse_token(path: &str, value: &Value) -> Result<Option<ResolvedToken>> {
    let obj = match value.as_object() {
        Some(obj) => obj,
        None => return Ok(None),
    };

    let token_type = match obj
        .get("$type")
        .and_then(|v| v.as_str())
        .and_then(parse_token_type)
    {
        Some(t) => t,
        None => return Ok(None),
    };

    let token_value = obj.get("$value").cloned().unwrap_or(Value::Null);
    let value = match convert_token_value(&token_value, token_type) {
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

    let description = obj
        .get("$description")
        .and_then(|v| v.as_str())
        .map(String::from);

    let name = path.split('.').next_back().unwrap_or("").to_string();

    Ok(Some(ResolvedToken {
        path: path.to_string(),
        name,
        token_type,
        value,
        scope: None, // Populated from extensions in resolver phase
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

/// Convert a JSON value to a TokenValue.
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
        TokenType::Color => {
            // For now, just convert to string (will be expanded)
            value.as_str().map(|s| TokenValue::String(s.to_string()))
        }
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

    let font_family = map.get("fontFamily").and_then(parse_font_family_value);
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
    let map = value.as_object()?;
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
    let map = value.as_object()?;

    // duration can be a string or object
    let duration = match map.get("duration")? {
        v @ Value::String(_) => parse_duration_value(v)?,
        v => parse_duration_object(v)?,
    };

    // delay is optional, same forms as duration
    let delay = map.get("delay").and_then(|v| match v {
        Value::String(_) => parse_duration_value(v),
        _ => parse_duration_object(v),
    });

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

fn parse_duration_object(value: &Value) -> Option<DurationValue> {
    let map = value.as_object()?;
    let val = map.get("value")?.as_f64()?;
    let unit = map.get("unit")?.as_str()?.to_string();
    Some(DurationValue { value: val, unit })
}

fn parse_cubic_bezier_value(value: &Value) -> Option<CubicBezierValue> {
    let arr = value.as_array()?;
    if arr.len() != 4 {
        return None;
    }
    let coords: [f64; 4] = arr.iter().map(|v| v.as_f64()).collect::<Option<Vec<_>>>()?[..]
        .try_into()
        .ok()?;
    Some(CubicBezierValue(coords))
}

fn parse_shadow_value(value: &Value) -> Option<ShadowValue> {
    let map = value.as_object()?;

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
    let map = value.as_object()?;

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
    let map = value.as_object()?;

    let stops: Vec<GradientStop> = map
        .get("stops")?
        .as_array()?
        .iter()
        .map(|stop| {
            let map = stop.as_object()?;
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
    let map = value.as_object()?;
    let dash_array = match map.get("dashArray") {
        Some(v) => {
            let arr = v.as_array()?;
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

    #[test]
    fn test_dimension_object_is_rejected() {
        let json = r#"{"spacing":{"sm":{"$type":"dimension","$value":{"value":1,"unit":"rem"}}}}"#;

        let result = parse(json);
        assert!(
            result.is_err(),
            "object-form dimension must fail loudly, not drop silently"
        );
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("spacing.sm") && msg.contains("DTCG"),
            "error should name the token and reference DTCG: {}",
            msg
        );
    }

    #[test]
    fn test_dimension_reference_is_kept_for_resolver() {
        let json = r#"{"spacing":{"sm":{"$type":"dimension","$value":"1rem"},"gap":{"$type":"dimension","$value":"{spacing.sm}"}}}"#;

        let batch = parse(json).unwrap();
        let gap = batch
            .tokens
            .iter()
            .find(|t| t.path == "spacing.gap")
            .unwrap();
        match &gap.value {
            TokenValue::String(s) => assert_eq!(s, "{spacing.sm}"),
            other => panic!(
                "alias dimension should stay a reference string, got {:?}",
                other
            ),
        }
    }

    #[test]
    fn test_font_weight_number() {
        let json = r#"{"font.bold":{"$type":"fontWeight","$value":700}}"#;
        let batch = parse(json).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::FontWeight(FontWeightValue::Number(n)) => assert_eq!(*n, 700),
            other => panic!("expected FontWeight::Number, got {:?}", other),
        }
    }

    #[test]
    fn test_font_weight_named() {
        let json = r#"{"font.bold":{"$type":"fontWeight","$value":"bold"}}"#;
        let batch = parse(json).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::FontWeight(FontWeightValue::Named(s)) => assert_eq!(s, "bold"),
            other => panic!("expected FontWeight::Named, got {:?}", other),
        }
    }

    #[test]
    fn test_duration_string() {
        let json = r#"{"duration.fast":{"$type":"duration","$value":"200ms"}}"#;
        let batch = parse(json).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::Duration(d) => {
                assert_eq!(d.value, 200.0);
                assert_eq!(d.unit, "ms");
            }
            other => panic!("expected Duration, got {:?}", other),
        }
    }

    #[test]
    fn test_duration_object() {
        let json = r#"{"duration.fast":{"$type":"duration","$value":{"value":1.5,"unit":"s"}}}"#;
        let batch = parse(json).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::Duration(d) => {
                assert_eq!(d.value, 1.5);
                assert_eq!(d.unit, "s");
            }
            other => panic!("expected Duration, got {:?}", other),
        }
    }

    #[test]
    fn test_transition() {
        let json = r#"{"transition.default":{"$type":"transition","$value":{"duration":"200ms","timingFunction":"ease"}}}"#;
        let batch = parse(json).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::Transition(t) => {
                assert_eq!(t.duration.value, 200.0);
                assert_eq!(t.duration.unit, "ms");
                assert_eq!(t.timing_function, "ease");
                assert!(t.delay.is_none());
            }
            other => panic!("expected Transition, got {:?}", other),
        }
    }

    #[test]
    fn test_cubic_bezier() {
        let json = r#"{"easing.default":{"$type":"cubicBezier","$value":[0.4, 0, 0.2, 1]}}"#;
        let batch = parse(json).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::CubicBezier(c) => assert_eq!(c.0, [0.4, 0.0, 0.2, 1.0]),
            other => panic!("expected CubicBezier, got {:?}", other),
        }
    }

    #[test]
    fn test_shadow_typed_value() {
        // Shadow tokens should be properly typed, not string-fallback.
        let json = r#"{"shadow.sm":{"$type":"shadow","$value":{"color":"rgba(0,0,0,0.1)","offsetX": "0px","offsetY":"2px","blur":"4px","spread":null}}}"#;
        let batch = parse(json).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::Shadow(s) => {
                assert_eq!(s.color, "rgba(0,0,0,0.1)");
                assert_eq!(s.offset_x.value, 0.0);
                assert_eq!(s.offset_x.unit, "px");
                assert_eq!(s.offset_y.value, 2.0);
                assert_eq!(s.blur.value, 4.0);
                assert!(s.spread.is_none());
            }
            other => panic!("expected Shadow, got {:?}", other),
        }
    }

    #[test]
    fn test_border_typed_value() {
        let json = r#"{"border.base":{"$type":"border","$value":{"color":"red","width":"1px","style":"solid"}}}"#;
        let batch = parse(json).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::Border(b) => {
                assert_eq!(b.color, "red");
                assert_eq!(b.width.value, 1.0);
                assert_eq!(b.style, "solid");
            }
            other => panic!("expected Border, got {:?}", other),
        }
    }

    #[test]
    fn test_gradient_typed_value() {
        let json = r#"{"gradient.linear":{"$type":"gradient","$value":{"stops":[{"color":"red","position":0},{"color":"blue","position":1}]}}}"#;
        let batch = parse(json).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::Gradient(g) => {
                assert_eq!(g.stops.len(), 2);
                assert_eq!(g.stops[0].color, "red");
                assert_eq!(g.stops[1].color, "blue");
            }
            other => panic!("expected Gradient, got {:?}", other),
        }
    }

    #[test]
    fn test_stroke_style_string() {
        let json = r#"{"stroke.solid":{"$type":"strokeStyle","$value":"solid"}}"#;
        let batch = parse(json).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::StrokeStyle(StrokeStyleValue::String(s)) => assert_eq!(s, "solid"),
            other => panic!("expected StrokeStyle::String, got {:?}", other),
        }
    }

    #[test]
    fn test_stroke_style_object() {
        let json = r#"{"stroke.dashed":{"$type":"strokeStyle","$value":{"dashArray":[5,3],"lineCap":"round"}}}"#;
        let batch = parse(json).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::StrokeStyle(StrokeStyleValue::Object {
                dash_array,
                line_cap,
            }) => {
                assert_eq!(dash_array.as_ref().unwrap(), &[5.0, 3.0]);
                assert_eq!(line_cap.as_ref().unwrap(), "round");
            }
            other => panic!("expected StrokeStyle::Object, got {:?}", other),
        }
    }
}

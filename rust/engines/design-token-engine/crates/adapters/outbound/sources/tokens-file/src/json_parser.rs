//! JSON parser for DTCG token files.

use anyhow::{Context, Result};
use domain_tokens::TokenRegistry;
use serde_json::Value;

/// Parse a JSON string into a token batch.
pub fn parse(content: &str) -> Result<TokenRegistry> {
    let json: Value = serde_json::from_str(content)
        .context("Failed to parse JSON — invalid syntax or encoding")?;

    // Keep serde_json's own key ordering and duplicate-key semantics.
    let tree = serde_yaml::to_value(json).context("Failed to adapt JSON token tree")?;
    super::dtcg::decode(&tree)
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain_tokens::ast::{FontWeightValue, StrokeStyleValue, TokenValue};

    #[test]
    fn normalizing_json_preserves_keys_and_json_duplicate_resolution() {
        let registry = parse(r#"{"!theme":{"$type":"number","$value":1,"$value":2}}"#).unwrap();
        assert_eq!(registry.tokens.len(), 1);
        assert_eq!(registry.tokens[0].path, "!theme");
        assert!(matches!(registry.tokens[0].value, TokenValue::Number(n) if n == 2.0));
    }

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

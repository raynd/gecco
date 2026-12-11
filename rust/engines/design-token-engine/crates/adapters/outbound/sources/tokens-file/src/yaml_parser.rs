//! YAML parser for DTCG token files.

use anyhow::{Context, Result};
use domain_tokens::TokenRegistry;
use serde_yaml::Value;

/// Parse a YAML string into a token batch.
pub fn parse(content: &str) -> Result<TokenRegistry> {
    let yaml: Value = serde_yaml::from_str(content)
        .context("Failed to parse YAML — invalid syntax or encoding")?;

    super::dtcg::decode(&yaml)
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain_tokens::ast::{FontWeightValue, StrokeStyleValue, TokenValue};

    #[test]
    fn test_parse_simple_color_yaml() {
        let yaml = "primary:\n  $type: color\n  $value: blue";

        let batch = parse(yaml);
        assert!(batch.is_ok());
        let batch = batch.unwrap();
        assert_eq!(batch.tokens.len(), 1);
        assert_eq!(batch.tokens[0].path, "primary");
        assert_eq!(batch.tokens[0].name, "primary");
    }

    #[test]
    fn test_parse_nested_tokens_yaml() {
        let yaml = "primary:\n  $type: color\n  $value: blue\nsecondary:\n  $type: color\n  $value: purple";

        let batch = parse(yaml);
        assert!(batch.is_ok());
        let batch = batch.unwrap();
        assert_eq!(batch.tokens.len(), 2);
        assert!(batch.tokens.iter().any(|t| t.path == "primary"));
        assert!(batch.tokens.iter().any(|t| t.path == "secondary"));
    }

    #[test]
    fn test_dimension_object_is_rejected_yaml() {
        let yaml =
            "spacing:\n  sm:\n    $type: dimension\n    $value:\n      value: 1\n      unit: rem";

        let result = parse(yaml);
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
    fn test_dimension_reference_is_kept_for_resolver_yaml() {
        let yaml = "spacing:\n  sm:\n    $type: dimension\n    $value: \"1rem\"\n  gap:\n    $type: dimension\n    $value: \"{spacing.sm}\"";

        let batch = parse(yaml).unwrap();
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
    fn test_font_weight_number_yaml() {
        let yaml = "font:\n  bold:\n    $type: fontWeight\n    $value: 700";
        let batch = parse(yaml).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::FontWeight(FontWeightValue::Number(n)) => assert_eq!(*n, 700),
            other => panic!("expected FontWeight::Number, got {:?}", other),
        }
    }

    #[test]
    fn test_font_weight_named_yaml() {
        let yaml = "font:\n  bold:\n    $type: fontWeight\n    $value: bold";
        let batch = parse(yaml).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::FontWeight(FontWeightValue::Named(s)) => assert_eq!(s, "bold"),
            other => panic!("expected FontWeight::Named, got {:?}", other),
        }
    }

    #[test]
    fn test_duration_string_yaml() {
        let yaml = "duration:\n  fast:\n    $type: duration\n    $value: \"200ms\"";
        let batch = parse(yaml).unwrap();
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
    fn test_duration_object_yaml() {
        let yaml =
            "duration:\n  fast:\n    $type: duration\n    $value:\n      value: 1.5\n      unit: s";
        let batch = parse(yaml).unwrap();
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
    fn test_transition_yaml() {
        let yaml = "transition:\n  default:\n    $type: transition\n    $value:\n      duration: \"200ms\"\n      timingFunction: ease";
        let batch = parse(yaml).unwrap();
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
    fn test_cubic_bezier_yaml() {
        let yaml = "easing:\n  default:\n    $type: cubicBezier\n    $value: [0.4, 0, 0.2, 1]";
        let batch = parse(yaml).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::CubicBezier(c) => assert_eq!(c.0, [0.4, 0.0, 0.2, 1.0]),
            other => panic!("expected CubicBezier, got {:?}", other),
        }
    }

    #[test]
    fn test_shadow_typed_value_yaml() {
        // Shadow tokens should be properly typed, not string-fallback.
        let yaml = "shadow:\n  sm:\n    $type: shadow\n    $value:\n      color: rgba(0,0,0,0.1)\n      offsetX: \"0px\"\n      offsetY: \"2px\"\n      blur: \"4px\"\n      spread: null";
        let batch = parse(yaml).unwrap();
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
    fn test_border_typed_value_yaml() {
        let yaml = "border:\n  base:\n    $type: border\n    $value:\n      color: red\n      width: \"1px\"\n      style: solid";
        let batch = parse(yaml).unwrap();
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
    fn test_gradient_typed_value_yaml() {
        let yaml = "gradient:\n  linear:\n    $type: gradient\n    $value:\n      stops:\n        - color: red\n          position: 0.0\n        - color: blue\n          position: 1.0";
        let batch = parse(yaml).unwrap();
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
    fn test_stroke_style_string_yaml() {
        let yaml = "stroke:\n  solid:\n    $type: strokeStyle\n    $value: solid";
        let batch = parse(yaml).unwrap();
        assert_eq!(batch.tokens.len(), 1);
        match &batch.tokens[0].value {
            TokenValue::StrokeStyle(StrokeStyleValue::String(s)) => assert_eq!(s, "solid"),
            other => panic!("expected StrokeStyle::String, got {:?}", other),
        }
    }

    #[test]
    fn test_stroke_style_object_yaml() {
        let yaml = "stroke:\n  dashed:\n    $type: strokeStyle\n    $value:\n      dashArray: [5, 3]\n      lineCap: round";
        let batch = parse(yaml).unwrap();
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

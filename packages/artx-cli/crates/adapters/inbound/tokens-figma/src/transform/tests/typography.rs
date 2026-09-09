use super::super::FigmaTransformer;
use super::{assert_numeric_mapping, type_mapping, value_response};
use artx_domain_tokens::ast::{FontFamilyValue, FontWeightValue, TokenType, TokenValue};
use serde_json::json;

#[test]
fn configured_typography_numeric_types_preserve_units_rounding_and_errors() {
    for (domain, scope, token_type) in [
        ("fontSize", "FONT_SIZE", TokenType::Dimension),
        ("lineHeight", "LINE_HEIGHT", TokenType::Number),
        ("letterSpacing", "LETTER_SPACING", TokenType::Number),
    ] {
        assert_numeric_mapping(domain, scope, token_type);
    }
}

#[test]
fn configured_font_family_preserves_strings_and_rejects_other_values() {
    for (selector, scope) in [
        ("FONT_FAMILY", "FONT_FAMILY"),
        ("FONT_FAMILY", "ALL_SCOPES"),
        ("ALL_SCOPES", "ALL_SCOPES"),
    ] {
        for raw in [
            json!("Inter, Arial"),
            json!(""),
            json!("  Inter  "),
            json!(["Inter"]),
            json!(400),
            json!(null),
        ] {
            let resp = value_response("STRING", &[scope], raw.clone());
            let result = FigmaTransformer::new(&resp)
                .with_type_mappings(vec![type_mapping(selector, "fontFamily")])
                .transform();
            if let Some(expected) = raw.as_str() {
                let registry = result.unwrap();
                assert_eq!(registry.tokens.len(), 1);
                assert_eq!(registry.tokens[0].token_type, TokenType::FontFamily);
                assert!(
                    matches!(&registry.tokens[0].value, TokenValue::FontFamily(FontFamilyValue::Single(value)) if value == expected)
                );
            } else {
                assert_eq!(
                    result.unwrap_err().to_string(),
                    "invalid font family value for 'Token/Value'"
                );
            }
        }
    }
}

#[test]
fn configured_font_weight_preserves_u16_boundaries_and_verbatim_names() {
    for (selector, scope) in [
        ("FONT_WEIGHT", "FONT_WEIGHT"),
        ("FONT_WEIGHT", "ALL_SCOPES"),
        ("ALL_SCOPES", "ALL_SCOPES"),
    ] {
        for raw in [
            json!(0),
            json!(700.0),
            json!(65535),
            json!("Regular"),
            json!("700"),
            json!(""),
            json!("  Unlisted  "),
            json!(-1),
            json!(65536),
            json!(400.5),
            json!(true),
            json!(null),
        ] {
            let resolved_type = if raw.is_string() { "STRING" } else { "FLOAT" };
            let resp = value_response(resolved_type, &[scope], raw.clone());
            let result = FigmaTransformer::new(&resp)
                .with_type_mappings(vec![type_mapping(selector, "fontWeight")])
                .transform();
            let expected = match &raw {
                serde_json::Value::String(value) => Some(FontWeightValue::Named(value.clone())),
                _ if raw == json!(0) => Some(FontWeightValue::Number(0)),
                _ if raw == json!(700.0) => Some(FontWeightValue::Number(700)),
                _ if raw == json!(65535) => Some(FontWeightValue::Number(65535)),
                _ => None,
            };
            if let Some(expected) = expected {
                let registry = result.unwrap();
                assert_eq!(registry.tokens.len(), 1);
                assert_eq!(registry.tokens[0].token_type, TokenType::FontWeight);
                assert_eq!(
                    serde_json::to_value(&registry.tokens[0].value).unwrap(),
                    serde_json::to_value(TokenValue::FontWeight(expected)).unwrap()
                );
            } else {
                assert_eq!(
                    result.unwrap_err().to_string(),
                    "invalid font weight value for 'Token/Value'"
                );
            }
        }
    }
}

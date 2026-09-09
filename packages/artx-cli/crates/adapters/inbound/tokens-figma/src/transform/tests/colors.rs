use super::super::FigmaTransformer;
use super::{response, variable};
use artx_domain_tokens::ast::{ColorValue, TokenType, TokenValue};
use serde_json::json;

#[test]
fn maps_color_variable() {
    let resp = response(
        vec![],
        vec![(
            "VariableID:1",
            variable(
                "VariableID:1",
                "Colors/Primary",
                "COLOR",
                &[],
                "collection-1",
                vec![("mode-1", json!({"r": 0.2, "g": 0.4, "b": 0.6, "a": 1.0}))],
            ),
        )],
    );

    let registry = FigmaTransformer::new(&resp).transform().unwrap();
    assert_eq!(registry.tokens.len(), 1);
    let token = &registry.tokens[0];
    assert_eq!(token.path, "colors.primary");
    assert_eq!(token.token_type, TokenType::Color);
    match &token.value {
        TokenValue::Color(ColorValue::Object { components, .. }) => {
            assert_eq!(components, &[0.2, 0.4, 0.6]);
        }
        other => panic!("expected color value, got {:?}", other),
    }
}

#[test]
fn color_variable_computes_hex_for_css_rendering() {
    // The CSS renderer needs hex; components alone render an empty value.
    let resp = response(
        vec![],
        vec![(
            "VariableID:1",
            variable(
                "VariableID:1",
                "Colors/Primary",
                "COLOR",
                &[],
                "collection-1",
                vec![("mode-1", json!({"r": 1.0, "g": 0.0, "b": 0.0, "a": 1.0}))],
            ),
        )],
    );

    let registry = FigmaTransformer::new(&resp).transform().unwrap();
    match &registry.tokens[0].value {
        TokenValue::Color(ColorValue::Object { hex, .. }) => {
            assert_eq!(hex.as_deref(), Some("#ff0000"));
        }
        other => panic!("expected color value, got {:?}", other),
    }
}

#[test]
fn color_variable_with_alpha_computes_eight_digit_hex() {
    let resp = response(
        vec![],
        vec![(
            "VariableID:1",
            variable(
                "VariableID:1",
                "Colors/Overlay",
                "COLOR",
                &[],
                "collection-1",
                vec![("mode-1", json!({"r": 0.0, "g": 0.0, "b": 0.0, "a": 0.5}))],
            ),
        )],
    );

    let registry = FigmaTransformer::new(&resp).transform().unwrap();
    match &registry.tokens[0].value {
        TokenValue::Color(ColorValue::Object { hex, .. }) => {
            assert_eq!(hex.as_deref(), Some("#00000080"));
        }
        other => panic!("expected color value, got {:?}", other),
    }
}

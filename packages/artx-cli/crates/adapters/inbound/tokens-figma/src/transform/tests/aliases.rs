use super::super::FigmaTransformer;
use super::{collection, response, type_mapping, variable};
use artx_domain_tokens::ast::{ColorValue, TokenType, TokenValue};
use serde_json::json;
use std::collections::HashMap;

#[test]
fn filtered_cross_domain_alias_retains_original_type_and_selected_mode() {
    let col = collection("c", "light", &[("light", "Light"), ("dark", "Dark")]);
    let alias = variable(
        "a",
        "Typography/Line Height",
        "FLOAT",
        &["LINE_HEIGHT"],
        "c",
        vec![
            ("light", json!({"type": "VARIABLE_ALIAS", "id": "b"})),
            ("dark", json!({"type": "VARIABLE_ALIAS", "id": "b"})),
        ],
    );
    let target = variable(
        "b",
        "Spacing/Base",
        "FLOAT",
        &["GAP"],
        "c",
        vec![
            ("light", json!(1.2000000476837158)),
            ("dark", json!(1.600000023841858)),
        ],
    );
    let resp = response(vec![("c", col)], vec![("a", alias), ("b", target)]);
    let transformer =
        FigmaTransformer::with_options(&resp, &HashMap::new(), &[], &["LINE_HEIGHT".to_string()])
            .with_type_mappings(vec![
                type_mapping("LINE_HEIGHT", "lineHeight"),
                type_mapping("GAP", "spacing"),
            ]);
    for (registry, expected) in [
        (transformer.transform().unwrap(), 1.2),
        (transformer.transform_for_mode("dark").unwrap(), 1.6),
        (transformer.transform_for_mode("missing").unwrap(), 1.2),
    ] {
        assert_eq!(registry.tokens.len(), 1);
        let token = &registry.tokens[0];
        assert_eq!(token.path, "typography.line-height");
        assert_eq!(token.token_type, TokenType::Number);
        assert!(matches!(token.value, TokenValue::Number(value) if value == expected));
    }
}

#[test]
fn converts_variable_alias_to_reference_string() {
    let resp = response(
        vec![],
        vec![
            (
                "VariableID:base",
                variable(
                    "VariableID:base",
                    "Colors/Base Blue",
                    "COLOR",
                    &[],
                    "collection-1",
                    vec![("mode-1", json!({"r": 0.0, "g": 0.4, "b": 1.0, "a": 1.0}))],
                ),
            ),
            (
                "VariableID:alias",
                variable(
                    "VariableID:alias",
                    "Colors/Primary",
                    "COLOR",
                    &[],
                    "collection-1",
                    vec![(
                        "mode-1",
                        json!({"type": "VARIABLE_ALIAS", "id": "VariableID:base"}),
                    )],
                ),
            ),
        ],
    );

    let registry = FigmaTransformer::new(&resp).transform().unwrap();
    let alias_token = registry
        .tokens
        .iter()
        .find(|t| t.path == "colors.primary")
        .unwrap();

    match &alias_token.value {
        TokenValue::String(s) => assert_eq!(s, "{colors.base-blue}"),
        other => panic!("expected alias reference string, got {:?}", other),
    }
}

#[test]
fn alias_to_missing_target_fails_with_context() {
    let resp = response(
        vec![],
        vec![(
            "VariableID:alias",
            variable(
                "VariableID:alias",
                "Colors/Primary",
                "COLOR",
                &[],
                "collection-1",
                vec![(
                    "mode-1",
                    json!({"type": "VARIABLE_ALIAS", "id": "VariableID:missing"}),
                )],
            ),
        )],
    );

    let err = FigmaTransformer::new(&resp)
        .transform()
        .unwrap_err()
        .to_string();
    assert!(err.contains("not found in fetched variable set"));
    assert!(err.contains("VariableID:missing"));
}

// The domain resolver must detect cycles in transformed Figma aliases.
#[test]
fn circular_alias_chain_is_caught_by_domain_resolver() {
    let resp = response(
        vec![],
        vec![
            (
                "VariableID:a",
                variable(
                    "VariableID:a",
                    "Colors/A",
                    "COLOR",
                    &[],
                    "collection-1",
                    vec![(
                        "mode-1",
                        json!({"type": "VARIABLE_ALIAS", "id": "VariableID:b"}),
                    )],
                ),
            ),
            (
                "VariableID:b",
                variable(
                    "VariableID:b",
                    "Colors/B",
                    "COLOR",
                    &[],
                    "collection-1",
                    vec![(
                        "mode-1",
                        json!({"type": "VARIABLE_ALIAS", "id": "VariableID:a"}),
                    )],
                ),
            ),
        ],
    );

    let mut registry = FigmaTransformer::new(&resp).transform().unwrap();
    let err = registry
        .resolve_aliases()
        .expect_err("circular alias chain must be rejected");
    assert!(
        err.to_string().contains("Circular"),
        "expected circular reference error, got: {}",
        err
    );
}

// Inline filtered-out targets instead of emitting dangling alias references.
#[test]
fn alias_to_filtered_out_collection_inlines_literal_value() {
    let semantic = {
        let mut c = collection("collection-semantic", "mode-1", &[("mode-1", "Default")]);
        c.name = "Semantic".to_string();
        c
    };
    let primitives = {
        let mut c = collection("collection-primitives", "mode-1", &[("mode-1", "Default")]);
        c.name = "Primitives".to_string();
        c
    };

    let resp = response(
        vec![
            ("collection-semantic", semantic),
            ("collection-primitives", primitives),
        ],
        vec![
            (
                "VariableID:semantic-bg",
                variable(
                    "VariableID:semantic-bg",
                    "color/background",
                    "COLOR",
                    &[],
                    "collection-semantic",
                    vec![(
                        "mode-1",
                        json!({"type": "VARIABLE_ALIAS", "id": "VariableID:primitive-white"}),
                    )],
                ),
            ),
            (
                "VariableID:primitive-white",
                variable(
                    "VariableID:primitive-white",
                    // Inlining avoids collisions between filtered-out primitive paths.
                    "white",
                    "COLOR",
                    &[],
                    "collection-primitives",
                    vec![("mode-1", json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0}))],
                ),
            ),
        ],
    );

    // Exclude the alias target's collection from the output.
    let transformer =
        FigmaTransformer::with_options(&resp, &HashMap::new(), &["Semantic".to_string()], &[]);
    let registry = transformer.transform().unwrap();

    assert_eq!(
        registry.tokens.len(),
        1,
        "primitive must not leak into output"
    );
    let token = &registry.tokens[0];
    assert_eq!(token.path, "color.background");
    match &token.value {
        TokenValue::Color(ColorValue::Object { hex, .. }) => {
            assert_eq!(hex.as_deref(), Some("#ffffff"));
        }
        other => panic!("expected inlined literal color, got {other:?}"),
    }
}

use super::super::{FigmaTransformer, FigmaTypeMapping};
use super::{collection, response, type_mapping, value_response, variable};
use artx_domain_tokens::ast::{FontFamilyValue, FontWeightValue, TokenType, TokenValue};
use serde_json::json;
use std::collections::HashMap;

#[test]
fn matching_primitive_scopes_agree_and_conflicting_primitive_scopes_fall_back() {
    for (scopes, expected_type) in [
        (["LINE_HEIGHT", "LETTER_SPACING"], TokenType::Number),
        (["GAP", "FONT_SIZE"], TokenType::Dimension),
        (["LINE_HEIGHT", "FONT_SIZE"], TokenType::Dimension),
        (["FONT_WEIGHT", "LINE_HEIGHT"], TokenType::Dimension),
    ] {
        for scopes in [scopes, [scopes[1], scopes[0]]] {
            let resp = value_response("FLOAT", &scopes, json!(1.234567));
            let registry = FigmaTransformer::new(&resp).transform().unwrap();
            assert_eq!(registry.tokens[0].token_type, expected_type);
            match &registry.tokens[0].value {
                TokenValue::Number(value) if expected_type == TokenType::Number => {
                    assert_eq!(*value, 1.2346)
                }
                TokenValue::Dimension(value) if expected_type == TokenType::Dimension => {
                    assert_eq!(value.value, 1.2346);
                    assert_eq!(value.unit, "px");
                }
                other => panic!("unexpected value: {other:?}"),
            }
        }
    }
}

#[test]
fn collection_names_do_not_infer_types_and_string_all_scopes_falls_back_to_font_family() {
    for name in [
        "Colors",
        "Spacing",
        "Typography",
        "Breakpoints",
        "Line Height",
        "Font Weight",
    ] {
        for (resolved_type, raw, expected_type) in [
            ("FLOAT", json!(1.5), TokenType::Dimension),
            ("STRING", json!("Regular"), TokenType::FontFamily),
        ] {
            let mut resp = value_response(resolved_type, &["ALL_SCOPES"], raw);
            let mut col = collection("c", "m", &[("m", "Default")]);
            col.name = name.to_string();
            resp.meta.variable_collections.insert("c".to_string(), col);
            let registry = FigmaTransformer::new(&resp).transform().unwrap();
            assert_eq!(registry.tokens[0].token_type, expected_type);
            match &registry.tokens[0].value {
                TokenValue::Dimension(value) => {
                    assert_eq!(value.value, 1.5);
                    assert_eq!(value.unit, "px");
                }
                TokenValue::FontFamily(FontFamilyValue::Single(value)) => {
                    assert_eq!(value, "Regular")
                }
                other => panic!("unexpected value: {other:?}"),
            }
        }
    }
}

#[test]
fn configured_scope_matches_bypass_resolved_type_checks_but_all_scopes_does_not() {
    for (domain, scope, raw) in [
        ("spacing", "GAP", json!(8)),
        ("viewport", "WIDTH_HEIGHT", json!(800)),
        ("fontSize", "FONT_SIZE", json!(16)),
        ("lineHeight", "LINE_HEIGHT", json!(1.5)),
        ("letterSpacing", "LETTER_SPACING", json!(-0.5)),
        ("fontFamily", "FONT_FAMILY", json!("Inter")),
        ("fontWeight", "FONT_WEIGHT", json!(400)),
    ] {
        for (actual_scope, selector, count) in [
            (scope, scope, 1),
            ("ALL_SCOPES", scope, 0),
            (scope, "ALL_SCOPES", 0),
        ] {
            let resp = value_response("BOOLEAN", &[actual_scope], raw.clone());
            let registry = FigmaTransformer::new(&resp)
                .with_type_mappings(vec![type_mapping(selector, domain)])
                .transform()
                .unwrap();
            assert_eq!(
                registry.tokens.len(),
                count,
                "{domain}: {actual_scope}/{selector}"
            );
        }
    }
}

#[test]
fn maps_float_with_font_size_scope_to_dimension() {
    let resp = response(
        vec![],
        vec![(
            "VariableID:2",
            variable(
                "VariableID:2",
                "Typography/Body Size",
                "FLOAT",
                &["FONT_SIZE"],
                "collection-1",
                vec![("mode-1", json!(16.0))],
            ),
        )],
    );

    let registry = FigmaTransformer::new(&resp).transform().unwrap();
    let token = &registry.tokens[0];
    assert_eq!(token.token_type, TokenType::Dimension);
    match &token.value {
        TokenValue::Dimension(d) => {
            assert_eq!(d.value, 16.0);
            assert_eq!(d.unit, "px");
        }
        other => panic!("expected dimension value, got {:?}", other),
    }
}

#[test]
fn maps_string_font_family_scope() {
    let resp = response(
        vec![],
        vec![(
            "VariableID:3",
            variable(
                "VariableID:3",
                "Font/Family",
                "STRING",
                &["FONT_FAMILY"],
                "collection-1",
                vec![("mode-1", json!("Inter"))],
            ),
        )],
    );

    let registry = FigmaTransformer::new(&resp).transform().unwrap();
    let token = &registry.tokens[0];
    assert_eq!(token.token_type, TokenType::FontFamily);
    match &token.value {
        TokenValue::FontFamily(FontFamilyValue::Single(s)) => assert_eq!(s, "Inter"),
        other => panic!("expected font family value, got {:?}", other),
    }
}

#[test]
fn infers_supported_token_types_from_scopes() {
    let resp = response(
        vec![],
        vec![
            (
                "VariableID:line-height",
                variable(
                    "VariableID:line-height",
                    "Typography/Line Height",
                    "FLOAT",
                    &["LINE_HEIGHT"],
                    "collection-1",
                    vec![("mode-1", json!(1.5))],
                ),
            ),
            (
                "VariableID:opacity",
                variable(
                    "VariableID:opacity",
                    "Effects/Disabled Opacity",
                    "FLOAT",
                    &["OPACITY"],
                    "collection-1",
                    vec![("mode-1", json!(0.38))],
                ),
            ),
            (
                "VariableID:font-weight-name",
                variable(
                    "VariableID:font-weight-name",
                    "Typography/Weight Regular",
                    "STRING",
                    &["FONT_WEIGHT"],
                    "collection-1",
                    vec![("mode-1", json!("Regular"))],
                ),
            ),
            (
                "VariableID:font-weight-number",
                variable(
                    "VariableID:font-weight-number",
                    "Typography/Weight Bold",
                    "FLOAT",
                    &["FONT_WEIGHT"],
                    "collection-1",
                    vec![("mode-1", json!(700))],
                ),
            ),
        ],
    );

    let registry = FigmaTransformer::new(&resp).transform().unwrap();

    let line_height = registry
        .tokens
        .iter()
        .find(|token| token.path == "typography.line-height")
        .unwrap();
    assert_eq!(line_height.token_type, TokenType::Number);
    assert!(matches!(line_height.value, TokenValue::Number(1.5)));

    let opacity = registry
        .tokens
        .iter()
        .find(|token| token.path == "effects.disabled-opacity")
        .unwrap();
    assert_eq!(opacity.token_type, TokenType::Number);
    assert!(matches!(opacity.value, TokenValue::Number(0.38)));

    let named_weight = registry
        .tokens
        .iter()
        .find(|token| token.path == "typography.weight-regular")
        .unwrap();
    assert_eq!(named_weight.token_type, TokenType::FontWeight);
    assert!(matches!(
        &named_weight.value,
        TokenValue::FontWeight(FontWeightValue::Named(value)) if value == "Regular"
    ));

    let numeric_weight = registry
        .tokens
        .iter()
        .find(|token| token.path == "typography.weight-bold")
        .unwrap();
    assert_eq!(numeric_weight.token_type, TokenType::FontWeight);
    assert!(matches!(
        numeric_weight.value,
        TokenValue::FontWeight(FontWeightValue::Number(700))
    ));
}

#[test]
fn falls_back_to_resolved_type_for_unknown_or_ambiguous_scopes() {
    let resp = response(
        vec![],
        vec![
            (
                "VariableID:unknown-scope",
                variable(
                    "VariableID:unknown-scope",
                    "Layout/Content",
                    "FLOAT",
                    &["TEXT_CONTENT"],
                    "collection-1",
                    vec![("mode-1", json!(24))],
                ),
            ),
            (
                "VariableID:ambiguous-scopes",
                variable(
                    "VariableID:ambiguous-scopes",
                    "Typography/Shared Size",
                    "FLOAT",
                    &["FONT_SIZE", "LINE_HEIGHT"],
                    "collection-1",
                    vec![("mode-1", json!(16))],
                ),
            ),
        ],
    );

    let registry = FigmaTransformer::new(&resp).transform().unwrap();
    assert!(registry
        .tokens
        .iter()
        .all(|token| token.token_type == TokenType::Dimension));
}

#[test]
fn rejects_boolean_variables_explicitly() {
    let resp = response(
        vec![],
        vec![(
            "VariableID:4",
            variable(
                "VariableID:4",
                "Flags/Enabled",
                "BOOLEAN",
                &[],
                "collection-1",
                vec![("mode-1", json!(true))],
            ),
        )],
    );

    let err = FigmaTransformer::new(&resp)
        .transform()
        .unwrap_err()
        .to_string();
    assert!(err.contains("unsupported figma variable type"));
    assert!(err.contains("BOOLEAN"));
}

#[test]
fn rejects_string_without_recognized_scope() {
    let resp = response(
        vec![],
        vec![(
            "VariableID:5",
            variable(
                "VariableID:5",
                "Meta/Description",
                "STRING",
                &[],
                "collection-1",
                vec![("mode-1", json!("hello"))],
            ),
        )],
    );

    let err = FigmaTransformer::new(&resp)
        .transform()
        .unwrap_err()
        .to_string();
    assert!(err.contains("unsupported figma variable type"));
}

#[test]
fn scope_filter_restricts_to_matching_scopes() {
    let coll = collection("collection-1", "mode-1", &[("mode-1", "Default")]);
    let resp = response(
        vec![("collection-1", coll)],
        vec![
            (
                "VariableID:gap",
                variable(
                    "VariableID:gap",
                    "Spacing/Gap",
                    "FLOAT",
                    &["GAP"],
                    "collection-1",
                    vec![("mode-1", json!(8.0))],
                ),
            ),
            (
                "VariableID:font-size",
                variable(
                    "VariableID:font-size",
                    "Typography/Font Size",
                    "FLOAT",
                    &["FONT_SIZE"],
                    "collection-1",
                    vec![("mode-1", json!(16.0))],
                ),
            ),
        ],
    );

    let transformer =
        FigmaTransformer::with_options(&resp, &HashMap::new(), &[], &["FONT_SIZE".to_string()]);
    let registry = transformer.transform().unwrap();
    assert_eq!(registry.tokens.len(), 1);
    assert_eq!(registry.tokens[0].path, "typography.font-size");
}

#[test]
fn type_mappings_filter_by_scope() {
    let mut col = collection("col-1", "mode-1", &[("mode-1", "Default")]);
    col.name = "Spacing".to_string();
    let resp = response(
        vec![("col-1", col)],
        vec![
            (
                "v1",
                variable(
                    "v1",
                    "spacing/sm",
                    "FLOAT",
                    &["GAP"],
                    "col-1",
                    vec![("mode-1", json!(8.0))],
                ),
            ),
            (
                "v2",
                variable(
                    "v2",
                    "typography/body",
                    "FLOAT",
                    &["FONT_SIZE"],
                    "col-1",
                    vec![("mode-1", json!(16.0))],
                ),
            ),
        ],
    );

    let transformer = FigmaTransformer::new(&resp).with_type_mappings(vec![FigmaTypeMapping {
        scope: Some("GAP".to_string()),
        name: None,
        domain_type: "spacing".to_string(),
    }]);
    let registry = transformer.transform().unwrap();

    // Only GAP variable should be emitted; FONT_SIZE variable skipped
    assert_eq!(registry.tokens.len(), 1);
    assert_eq!(registry.tokens[0].path, "spacing.sm");
    assert!(matches!(
        registry.tokens[0].token_type,
        TokenType::Dimension
    ));
}

#[test]
fn type_mappings_multiple_scopes_in_one_collection() {
    let mut col = collection("col-1", "mode-1", &[("mode-1", "Default")]);
    col.name = "Typography".to_string();
    let resp = response(
        vec![("col-1", col)],
        vec![
            (
                "v1",
                variable(
                    "v1",
                    "type/body/font-size",
                    "FLOAT",
                    &["FONT_SIZE"],
                    "col-1",
                    vec![("mode-1", json!(16.0))],
                ),
            ),
            (
                "v2",
                variable(
                    "v2",
                    "type/body/line-height",
                    "FLOAT",
                    &["LINE_HEIGHT"],
                    "col-1",
                    vec![("mode-1", json!(24.0))],
                ),
            ),
            (
                "v3",
                variable(
                    "v3",
                    "type/body/font-family",
                    "STRING",
                    &["FONT_FAMILY"],
                    "col-1",
                    vec![("mode-1", json!("Inter"))],
                ),
            ),
        ],
    );

    let transformer = FigmaTransformer::new(&resp).with_type_mappings(vec![
        FigmaTypeMapping {
            scope: Some("FONT_SIZE".to_string()),
            name: None,
            domain_type: "fontSize".to_string(),
        },
        FigmaTypeMapping {
            scope: Some("LINE_HEIGHT".to_string()),
            name: None,
            domain_type: "dimension".to_string(),
        },
        // FONT_FAMILY not in mappings → skipped
    ]);
    let registry = transformer.transform().unwrap();

    assert_eq!(registry.tokens.len(), 2);
    let paths: Vec<&str> = registry.tokens.iter().map(|t| t.path.as_str()).collect();
    assert!(paths.contains(&"type.body.font-size"));
    assert!(paths.contains(&"type.body.line-height"));
}

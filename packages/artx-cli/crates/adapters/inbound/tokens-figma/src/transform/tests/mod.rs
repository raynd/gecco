use crate::types::{FigmaMode, FigmaVariable, FigmaVariableCollection, FigmaVariablesResponse};

mod aliases;
mod breakpoints;
mod collections;
mod colors;
mod general;
mod mapping;
mod modes;
mod spacing;
mod typography;

fn value_response(
    resolved_type: &str,
    scopes: &[&str],
    raw: serde_json::Value,
) -> FigmaVariablesResponse {
    let value = variable(
        "v",
        "Token/Value",
        resolved_type,
        scopes,
        "c",
        vec![("m", raw)],
    );
    response(vec![], vec![("v", value)])
}

fn type_mapping(scope: &str, domain_type: &str) -> super::FigmaTypeMapping {
    super::FigmaTypeMapping {
        scope: Some(scope.to_string()),
        name: None,
        domain_type: domain_type.to_string(),
    }
}

fn assert_numeric_mapping(
    domain_type: &str,
    scope: &str,
    expected_type: artx_domain_tokens::ast::TokenType,
) {
    use artx_domain_tokens::ast::{TokenType, TokenValue};
    use serde_json::json;

    for (selector, actual_scope) in [
        (scope, scope),
        (scope, "ALL_SCOPES"),
        ("ALL_SCOPES", "ALL_SCOPES"),
    ] {
        for (raw, expected) in [
            (0.0, 0.0),
            (1.600000023841858, 1.6),
            (12.34567, 12.3457),
            (-12.34567, -12.3457),
        ] {
            let resp = value_response("FLOAT", &[actual_scope], json!(raw));
            let registry = super::FigmaTransformer::new(&resp)
                .with_type_mappings(vec![type_mapping(selector, domain_type)])
                .transform()
                .unwrap();
            assert_eq!(registry.tokens.len(), 1);
            let token = &registry.tokens[0];
            assert_eq!(token.token_type, expected_type);
            match &token.value {
                TokenValue::Dimension(value) if expected_type == TokenType::Dimension => {
                    assert_eq!(value.value, expected);
                    assert_eq!(value.unit, "px");
                }
                TokenValue::Number(value) if expected_type == TokenType::Number => {
                    assert_eq!(*value, expected)
                }
                other => panic!("unexpected {domain_type} value: {other:?}"),
            }
        }
        for raw in [
            json!("16"),
            json!(true),
            json!(null),
            json!([]),
            json!({"value": 16, "unit": "px"}),
        ] {
            let resp = value_response("FLOAT", &[actual_scope], raw);
            let error = super::FigmaTransformer::new(&resp)
                .with_type_mappings(vec![type_mapping(selector, domain_type)])
                .transform()
                .unwrap_err();
            assert_eq!(error.to_string(), "invalid numeric value for 'Token/Value'");
        }
    }
}

fn collection(id: &str, default_mode_id: &str, modes: &[(&str, &str)]) -> FigmaVariableCollection {
    FigmaVariableCollection {
        id: id.to_string(),
        name: "Collection".to_string(),
        modes: modes
            .iter()
            .map(|(mode_id, name)| FigmaMode {
                mode_id: mode_id.to_string(),
                name: name.to_string(),
            })
            .collect(),
        default_mode_id: default_mode_id.to_string(),
        variable_ids: vec![],
    }
}

fn variable(
    id: &str,
    name: &str,
    resolved_type: &str,
    scopes: &[&str],
    collection_id: &str,
    values: Vec<(&str, serde_json::Value)>,
) -> FigmaVariable {
    FigmaVariable {
        id: id.to_string(),
        name: name.to_string(),
        variable_collection_id: collection_id.to_string(),
        resolved_type: resolved_type.to_string(),
        scopes: scopes.iter().map(|s| s.to_string()).collect(),
        values_by_mode: values
            .into_iter()
            .map(|(mode, v)| (mode.to_string(), v))
            .collect(),
        hidden_from_publishing: None,
        description: None,
    }
}

fn response(
    collections: Vec<(&str, FigmaVariableCollection)>,
    variables: Vec<(&str, FigmaVariable)>,
) -> FigmaVariablesResponse {
    use crate::types::FigmaVariablesMeta;

    FigmaVariablesResponse {
        status: Some(200),
        error: Some(false),
        meta: FigmaVariablesMeta {
            variable_collections: collections
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            variables: variables
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        },
    }
}

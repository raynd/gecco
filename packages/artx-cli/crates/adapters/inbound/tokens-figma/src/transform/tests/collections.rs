use super::super::FigmaTransformer;
use super::{collection, response, variable};
use crate::errors::FigmaError;
use crate::types::FigmaVariablesResponse;
use serde_json::json;
use std::collections::HashMap;

#[test]
fn collections_allow_list_restricts_to_named_collections() {
    let mut spacing = collection("collection-spacing", "mode-1", &[("mode-1", "Default")]);
    spacing.name = "Spacing".to_string();
    let mut colors = collection("collection-color", "mode-1", &[("mode-1", "Default")]);
    colors.name = "Colors".to_string();

    let resp = response(
        vec![
            ("collection-spacing", spacing),
            ("collection-color", colors),
        ],
        vec![
            (
                "VariableID:spacing",
                variable(
                    "VariableID:spacing",
                    "Spacing/Small",
                    "FLOAT",
                    &[],
                    "collection-spacing",
                    vec![("mode-1", json!(4.0))],
                ),
            ),
            (
                "VariableID:color",
                variable(
                    "VariableID:color",
                    "Colors/Primary",
                    "COLOR",
                    &[],
                    "collection-color",
                    vec![("mode-1", json!({"r": 1.0, "g": 0.0, "b": 0.0, "a": 1.0}))],
                ),
            ),
        ],
    );

    let transformer =
        FigmaTransformer::with_options(&resp, &HashMap::new(), &["Colors".to_string()], &[]);
    let registry = transformer.transform().unwrap();
    assert_eq!(registry.tokens.len(), 1);
    assert_eq!(registry.tokens[0].path, "colors.primary");
}

fn named_collections(names: &[&str]) -> FigmaVariablesResponse {
    let mut resp = response(vec![], vec![]);
    for (index, name) in names.iter().enumerate() {
        let id = format!("collection-{index}");
        let mut col = collection(&id, "light", &[("light", "Light"), ("dark", "Dark")]);
        col.name = name.to_string();
        resp.meta.variable_collections.insert(id, col);
    }
    resp
}

fn assert_missing_collections(
    transformer: &FigmaTransformer<'_>,
    missing: &[&str],
    available: &[&str],
) {
    for result in [
        transformer.transform().map(|_| ()),
        transformer.transform_responsive().map(|_| ()),
        transformer.transform_for_mode("light").map(|_| ()),
        transformer.transform_all_modes().map(|_| ()),
    ] {
        let err = result.expect_err("missing collections must fail every transform entry point");
        let Some(FigmaError::MissingCollections {
            requested,
            available: actual_available,
        }) = err.downcast_ref::<FigmaError>()
        else {
            panic!("expected missing-collection error, got {err:#}");
        };
        assert_eq!(
            requested.iter().map(String::as_str).collect::<Vec<_>>(),
            missing
        );
        assert_eq!(
            actual_available
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            available
        );
        assert!(err.to_string().contains("source.figma.collection"));
    }
}

#[test]
fn renamed_collection_fails_with_requested_and_available_names() {
    let resp = named_collections(&["Typography", "Color Semantics", "Spacing"]);
    let transformer = FigmaTransformer::with_options(
        &resp,
        &HashMap::new(),
        &["Color Primitives".to_string()],
        &[],
    );
    assert_missing_collections(
        &transformer,
        &["Color Primitives"],
        &["Color Semantics", "Spacing", "Typography"],
    );
}

#[test]
fn partial_collection_match_reports_all_missing_names_deterministically() {
    let resp = named_collections(&["Typography", "Spacing", "Spacing"]);
    let transformer = FigmaTransformer::with_options(
        &resp,
        &HashMap::new(),
        &[
            "Unknown".to_string(),
            "Spacing".to_string(),
            "Color Primitives".to_string(),
            "Unknown".to_string(),
        ],
        &[],
    );
    assert_missing_collections(
        &transformer,
        &["Color Primitives", "Unknown"],
        &["Spacing", "Typography"],
    );
}

#[test]
fn configured_collection_requires_the_same_exact_name_as_filtering() {
    let resp = named_collections(&["Color Primitives"]);
    let transformer = FigmaTransformer::with_options(
        &resp,
        &HashMap::new(),
        &["color primitives".to_string()],
        &[],
    );
    assert_missing_collections(&transformer, &["color primitives"], &["Color Primitives"]);
}

#[test]
fn configured_collection_fails_when_api_returns_no_collections() {
    let resp = response(vec![], vec![]);
    let transformer = FigmaTransformer::with_options(
        &resp,
        &HashMap::new(),
        &["Color Primitives".to_string()],
        &[],
    );
    assert_missing_collections(&transformer, &["Color Primitives"], &[]);
}

#[test]
fn existing_empty_collection_is_not_a_missing_collection() {
    let resp = named_collections(&["Color Primitives"]);
    let transformer = FigmaTransformer::with_options(
        &resp,
        &HashMap::new(),
        &["Color Primitives".to_string()],
        &[],
    );
    assert!(transformer.transform().unwrap().tokens.is_empty());
    assert!(transformer
        .transform_responsive()
        .unwrap()
        .tokens
        .is_empty());
    assert!(transformer
        .transform_for_mode("light")
        .unwrap()
        .tokens
        .is_empty());
    assert_eq!(transformer.transform_all_modes().unwrap().len(), 2);
}

#[test]
fn unrestricted_empty_response_remains_valid() {
    let resp = response(vec![], vec![]);
    let transformer = FigmaTransformer::new(&resp);
    assert!(transformer.transform().unwrap().tokens.is_empty());
    assert!(transformer
        .transform_responsive()
        .unwrap()
        .tokens
        .is_empty());
    assert_eq!(transformer.transform_all_modes().unwrap().len(), 1);
}

#[test]
fn collection_discovery_exact_name_match() {
    let mut col = collection("col-1", "mode-1", &[("mode-1", "Default")]);
    col.name = "Typography".to_string();
    let resp = response(vec![("col-1", col)], vec![]);
    let transformer = FigmaTransformer::new(&resp);
    assert_eq!(
        transformer.find_collection_id_by_name("Typography"),
        Some("col-1".to_string())
    );
}

#[test]
fn collection_discovery_fuzzy_name_match() {
    let mut col = collection("col-2", "mode-1", &[("mode-1", "Default")]);
    col.name = "Color Primitives".to_string();
    let resp = response(vec![("col-2", col)], vec![]);
    let transformer = FigmaTransformer::new(&resp);
    assert_eq!(
        transformer.find_collection_id_by_name("color primitives"),
        Some("col-2".to_string())
    );
    assert_eq!(
        transformer.find_collection_id_by_name("Color-Primitives"),
        Some("col-2".to_string())
    );
}

#[test]
fn collection_discovery_not_found_returns_none() {
    let mut col = collection("col-1", "mode-1", &[("mode-1", "Default")]);
    col.name = "Typography".to_string();
    let resp = response(vec![("col-1", col)], vec![]);
    let transformer = FigmaTransformer::new(&resp);
    assert_eq!(transformer.find_collection_id_by_name("Spacing"), None);
}

#[test]
fn singular_collection_config_field_works() {
    // Config merges singular collection selection into the allow-list.
    let mut col_a = collection("col-a", "m1", &[("m1", "Default")]);
    col_a.name = "Spacing".to_string();
    let mut col_b = collection("col-b", "m1", &[("m1", "Default")]);
    col_b.name = "Typography".to_string();

    let resp = response(
        vec![("col-a", col_a), ("col-b", col_b)],
        vec![
            (
                "v1",
                variable(
                    "v1",
                    "spacing/sm",
                    "FLOAT",
                    &["GAP"],
                    "col-a",
                    vec![("m1", json!(8.0))],
                ),
            ),
            (
                "v2",
                variable(
                    "v2",
                    "type/body",
                    "FLOAT",
                    &["FONT_SIZE"],
                    "col-b",
                    vec![("m1", json!(16.0))],
                ),
            ),
        ],
    );

    let transformer =
        FigmaTransformer::with_options(&resp, &HashMap::new(), &["Spacing".to_string()], &[]);
    let registry = transformer.transform().unwrap();
    assert_eq!(registry.tokens.len(), 1);
    assert_eq!(registry.tokens[0].path, "spacing.sm");
}

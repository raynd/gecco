use super::super::{FigmaTransformer, DEFAULT_MODE_NAME};
use super::{collection, response, variable};
use artx_domain_tokens::ast::{ColorValue, TokenValue};
use serde_json::json;
use std::collections::HashMap;

#[test]
fn uses_collection_default_mode_when_available() {
    let resp = response(
        vec![(
            "collection-1",
            collection(
                "collection-1",
                "mode-dark",
                &[("mode-light", "Light"), ("mode-dark", "Dark")],
            ),
        )],
        vec![(
            "VariableID:1",
            variable(
                "VariableID:1",
                "Colors/Surface",
                "COLOR",
                &[],
                "collection-1",
                vec![
                    (
                        "mode-light",
                        json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0}),
                    ),
                    ("mode-dark", json!({"r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0})),
                ],
            ),
        )],
    );

    let registry = FigmaTransformer::new(&resp).transform().unwrap();
    let token = &registry.tokens[0];
    match &token.value {
        TokenValue::Color(ColorValue::Object { components, .. }) => {
            assert_eq!(components, &[0.0, 0.0, 0.0]); // dark = default mode
        }
        other => panic!("expected color value, got {:?}", other),
    }
}

// A realistic light/dark collection still uses its default in transform().
#[test]
fn real_world_shaped_light_dark_collection_picks_default_mode() {
    let resp = response(
        vec![(
            "VariableCollectionId:3:60",
            collection(
                "VariableCollectionId:3:60",
                "3:1",
                &[("3:1", "Light"), ("3:2", "Dark")],
            ),
        )],
        vec![(
            "VariableID:3:100",
            variable(
                "VariableID:3:100",
                "color/background",
                "COLOR",
                &[],
                "VariableCollectionId:3:60",
                vec![
                    ("3:1", json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0})),
                    ("3:2", json!({"r": 0.05, "g": 0.05, "b": 0.05, "a": 1.0})),
                ],
            ),
        )],
    );

    let registry = FigmaTransformer::new(&resp).transform().unwrap();
    let token = &registry.tokens[0];
    match &token.value {
        TokenValue::Color(ColorValue::Object { components, .. }) => {
            assert_eq!(components, &[1.0, 1.0, 1.0]); // Light = default mode
        }
        other => panic!("expected color value, got {:?}", other),
    }
}

#[test]
fn available_modes_returns_only_multi_mode_collections() {
    let resp = response(
        vec![
            (
                "collection-spacing",
                collection("collection-spacing", "mode-1", &[("mode-1", "Default")]),
            ),
            (
                "collection-color",
                collection(
                    "collection-color",
                    "mode-light",
                    &[("mode-light", "Light"), ("mode-dark", "Dark")],
                ),
            ),
        ],
        vec![
            (
                "VariableID:spacing",
                variable(
                    "VariableID:spacing",
                    "Spacing/Sm",
                    "FLOAT",
                    &["GAP"],
                    "collection-spacing",
                    vec![("mode-1", json!(8.0))],
                ),
            ),
            (
                "VariableID:color",
                variable(
                    "VariableID:color",
                    "Colors/Surface",
                    "COLOR",
                    &[],
                    "collection-color",
                    vec![
                        (
                            "mode-light",
                            json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0}),
                        ),
                        ("mode-dark", json!({"r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0})),
                    ],
                ),
            ),
        ],
    );

    let transformer = FigmaTransformer::new(&resp);
    // Single-mode "Spacing" collection must not be treated as a theme.
    assert_eq!(transformer.available_modes(), vec!["dark", "light"]);
}

#[test]
fn available_modes_is_empty_when_no_themed_collections_exist() {
    let resp = response(
        vec![(
            "collection-spacing",
            collection("collection-spacing", "mode-1", &[("mode-1", "Default")]),
        )],
        vec![(
            "VariableID:spacing",
            variable(
                "VariableID:spacing",
                "Spacing/Sm",
                "FLOAT",
                &["GAP"],
                "collection-spacing",
                vec![("mode-1", json!(8.0))],
            ),
        )],
    );

    assert!(FigmaTransformer::new(&resp).available_modes().is_empty());
}

#[test]
fn transform_for_mode_selects_themed_value_and_falls_back_for_untethemed_collections() {
    let resp = response(
        vec![
            (
                "collection-spacing",
                collection("collection-spacing", "mode-1", &[("mode-1", "Default")]),
            ),
            (
                "collection-color",
                collection(
                    "collection-color",
                    "mode-light",
                    &[("mode-light", "Light"), ("mode-dark", "Dark")],
                ),
            ),
        ],
        vec![
            (
                "VariableID:spacing",
                variable(
                    "VariableID:spacing",
                    "Spacing/Sm",
                    "FLOAT",
                    &["GAP"],
                    "collection-spacing",
                    vec![("mode-1", json!(8.0))],
                ),
            ),
            (
                "VariableID:color",
                variable(
                    "VariableID:color",
                    "Colors/Surface",
                    "COLOR",
                    &[],
                    "collection-color",
                    vec![
                        (
                            "mode-light",
                            json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0}),
                        ),
                        ("mode-dark", json!({"r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0})),
                    ],
                ),
            ),
        ],
    );

    let transformer = FigmaTransformer::new(&resp);

    let dark = transformer.transform_for_mode("dark").unwrap();
    let dark_color = dark
        .tokens
        .iter()
        .find(|t| t.path == "colors.surface")
        .unwrap();
    match &dark_color.value {
        TokenValue::Color(ColorValue::Object { components, .. }) => {
            assert_eq!(components, &[0.0, 0.0, 0.0]);
        }
        other => panic!("expected color, got {:?}", other),
    }
    // Untethemed collection falls back to its own default mode in both registries.
    let dark_spacing = dark.tokens.iter().find(|t| t.path == "spacing.sm").unwrap();
    match &dark_spacing.value {
        TokenValue::Dimension(d) => assert_eq!(d.value, 8.0),
        other => panic!("expected dimension, got {:?}", other),
    }

    let light = transformer.transform_for_mode("light").unwrap();
    let light_color = light
        .tokens
        .iter()
        .find(|t| t.path == "colors.surface")
        .unwrap();
    match &light_color.value {
        TokenValue::Color(ColorValue::Object { components, .. }) => {
            assert_eq!(components, &[1.0, 1.0, 1.0]);
        }
        other => panic!("expected color, got {:?}", other),
    }

    // Every mode registry is complete (contains all variables).
    assert_eq!(dark.tokens.len(), 2);
    assert_eq!(light.tokens.len(), 2);
}

#[test]
fn transform_all_modes_produces_one_registry_per_theme() {
    let resp = response(
        vec![(
            "collection-color",
            collection(
                "collection-color",
                "mode-light",
                &[("mode-light", "Light"), ("mode-dark", "Dark")],
            ),
        )],
        vec![(
            "VariableID:color",
            variable(
                "VariableID:color",
                "Colors/Surface",
                "COLOR",
                &[],
                "collection-color",
                vec![
                    (
                        "mode-light",
                        json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0}),
                    ),
                    ("mode-dark", json!({"r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0})),
                ],
            ),
        )],
    );

    let modes = FigmaTransformer::new(&resp).transform_all_modes().unwrap();
    let names: Vec<&str> = modes.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, vec!["dark", "light"]);
}

#[test]
fn transform_all_modes_falls_back_to_default_registry_when_themeless() {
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
                vec![("mode-1", json!({"r": 0.1, "g": 0.2, "b": 0.3, "a": 1.0}))],
            ),
        )],
    );

    let modes = FigmaTransformer::new(&resp).transform_all_modes().unwrap();
    assert_eq!(modes.len(), 1);
    assert_eq!(modes[0].0, DEFAULT_MODE_NAME);
}

#[test]
fn mode_map_normalizes_raw_figma_mode_names() {
    let resp = response(
        vec![(
            "collection-color",
            collection(
                "collection-color",
                "mode-1",
                &[("mode-1", "Mode 1"), ("mode-2", "Mode 2")],
            ),
        )],
        vec![(
            "VariableID:color",
            variable(
                "VariableID:color",
                "Colors/Surface",
                "COLOR",
                &[],
                "collection-color",
                vec![
                    ("mode-1", json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0})),
                    ("mode-2", json!({"r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0})),
                ],
            ),
        )],
    );

    let mut mode_aliases = HashMap::new();
    mode_aliases.insert("Mode 1".to_string(), "light".to_string());
    mode_aliases.insert("Mode 2".to_string(), "dark".to_string());

    let transformer = FigmaTransformer::with_mode_aliases(&resp, &mode_aliases);
    assert_eq!(transformer.available_modes(), vec!["dark", "light"]);

    let dark = transformer.transform_for_mode("dark").unwrap();
    match &dark.tokens[0].value {
        TokenValue::Color(ColorValue::Object { components, .. }) => {
            assert_eq!(components, &[0.0, 0.0, 0.0]);
        }
        other => panic!("expected color, got {:?}", other),
    }
}

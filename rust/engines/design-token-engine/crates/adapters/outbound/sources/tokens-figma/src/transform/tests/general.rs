use super::super::naming::normalize_path;
use super::super::FigmaTransformer;
use super::{response, variable};
use serde_json::json;

#[test]
fn normalizes_slash_path_to_dotted_kebab_case() {
    assert_eq!(normalize_path("Colors/Primary Base"), "colors.primary-base");
    assert_eq!(normalize_path("spacing/sm"), "spacing.sm");
    assert_eq!(normalize_path("Font/Family_Sans"), "font.family-sans");
}

#[test]
fn output_ordering_is_deterministic() {
    let resp = response(
        vec![],
        vec![
            (
                "VariableID:z",
                variable(
                    "VariableID:z",
                    "Colors/Zeta",
                    "COLOR",
                    &[],
                    "collection-1",
                    vec![("mode-1", json!({"r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0}))],
                ),
            ),
            (
                "VariableID:a",
                variable(
                    "VariableID:a",
                    "Colors/Alpha",
                    "COLOR",
                    &[],
                    "collection-1",
                    vec![("mode-1", json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0}))],
                ),
            ),
        ],
    );

    let registry = FigmaTransformer::new(&resp).transform().unwrap();
    let paths: Vec<&str> = registry.tokens.iter().map(|t| t.path.as_str()).collect();
    assert_eq!(paths, vec!["colors.alpha", "colors.zeta"]);
}

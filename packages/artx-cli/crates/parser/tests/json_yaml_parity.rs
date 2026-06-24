use std::path::PathBuf;

use artx_core::model::{ResolvedToken, TokenRegistry};
use parser::parse_file;

fn fixture(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("dtcg")
        .join(path)
}

fn canonical(mut registry: TokenRegistry) -> Vec<(String, String, String, Option<String>)> {
    registry.tokens.sort_by(|a, b| a.path.cmp(&b.path));
    registry
        .tokens
        .iter()
        .map(canonical_token)
        .collect()
}

fn canonical_token(token: &ResolvedToken) -> (String, String, String, Option<String>) {
    (
        token.path.clone(),
        token.name.clone(),
        format!("{:?}", token.token_type),
        serde_json::to_string(&token.value).ok(),
    )
}

fn assert_parity(json_name: &str, yaml_name: &str) {
    let json = parse_file(&fixture(json_name)).expect("failed to parse json fixture");
    let yaml = parse_file(&fixture(yaml_name)).expect("failed to parse yaml fixture");

    assert_eq!(
        canonical(json),
        canonical(yaml),
        "json/yaml parity mismatch for {} vs {}",
        json_name,
        yaml_name
    );
}

#[test]
fn json_yaml_parity_colors() {
    assert_parity("colors.json", "colors.yaml");
}

#[test]
fn json_yaml_parity_spacing() {
    assert_parity("spacing.json", "spacing.yaml");
}

#[test]
fn json_yaml_parity_typography() {
    assert_parity("typography.json", "typography.yaml");
}

#[test]
fn parses_references_json_fixture() {
    let parsed = parse_file(&fixture("references.json")).expect("failed to parse references.json");
    assert!(
        parsed.tokens.iter().any(|token| token.path == "colors.link"),
        "expected alias token path in references.json"
    );
}

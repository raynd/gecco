//! DTCG token file parser — JSON and YAML support.
//!
//! Parses both W3C DTCG 2025.10 JSON and human-friendly YAML formats into
//! the canonical domain model (artx-core::domain::dtcg).

use anyhow::{Context, Result};
use artx_core::domain::dtcg::ResolvedTokenBatch;
use std::path::Path;

pub mod errors;
pub mod json_parser;
pub mod yaml_parser;

/// Parse a token file (JSON or YAML) by extension.
///
/// Auto-detects format from file extension (.json, .yaml, .yml).
pub fn parse_file(path: &Path) -> Result<ResolvedTokenBatch> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read token file: {}", path.display()))?;

    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_lowercase();

    match extension.as_str() {
        "json" => json_parser::parse(&content),
        "yaml" | "yml" => yaml_parser::parse(&content),
        _ => Err(anyhow::anyhow!(
            "Unsupported file extension: {}. Use .json or .yaml",
            extension
        )),
    }
}

/// Parse a token string (JSON or YAML) by format name.
pub fn parse_string(content: &str, format: &str) -> Result<ResolvedTokenBatch> {
    match format.to_lowercase().as_str() {
        "json" => json_parser::parse(content),
        "yaml" | "yml" => yaml_parser::parse(content),
        _ => Err(anyhow::anyhow!(
            "Unsupported format: {}. Use 'json' or 'yaml'",
            format
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_json() {
        let json = r#"{"colors":{"$type":"color","primary":{"$value":{"colorSpace":"srgb","components":[0.388,0.400,0.945]}}}}"#;

        let batch = parse_string(json, "json");
        assert!(batch.is_ok(), "Failed to parse JSON: {:?}", batch.err());
    }

    #[test]
    fn test_parse_yaml() {
        let yaml = "colors:\n  $type: color\n  primary:\n    $value:\n      colorSpace: srgb\n      components: [0.388, 0.400, 0.945]";

        let batch = parse_string(yaml, "yaml");
        assert!(batch.is_ok(), "Failed to parse YAML: {:?}", batch.err());
    }
}

//! DTCG token file parser — JSON and YAML support.
//!
//! Parses both W3C DTCG 2025.10 JSON and human-friendly YAML formats into
//! the canonical model registry (artx-domain-tokens).

use anyhow::{Context, Result};
use artx_domain_tokens::TokenRegistry;
use artx_port_inbound::TokenSource;
use std::path::Path;

pub mod breakpoints;
pub mod document;
pub mod errors;
pub mod json_parser;
pub mod resolver;
pub mod source;
pub mod validation;
pub mod yaml_parser;

pub use source::{FileTokenLoader, MaterializedTokenLoader};

/// DTCG inbound adapter (JSON + YAML).
pub struct DtcgAdapter;

impl TokenSource for DtcgAdapter {
    fn parse(&self, input: &str) -> Result<TokenRegistry> {
        let trimmed = input.trim_start();

        // Fast-path detection, then graceful fallback.
        if trimmed.starts_with('{') || trimmed.starts_with('[') {
            return json_parser::parse(input).or_else(|_| yaml_parser::parse(input));
        }

        yaml_parser::parse(input).or_else(|_| json_parser::parse(input))
    }

    fn name(&self) -> &'static str {
        "dtcg"
    }

    fn supported_formats(&self) -> Vec<&'static str> {
        vec!["json", "yaml", "yml"]
    }
}

/// Parse a token file (JSON or YAML) by extension.
pub fn parse_file(path: &Path) -> Result<TokenRegistry> {
    let adapter = DtcgAdapter;
    parse_file_with_source(&adapter, path)
}

/// Parse a token file using a specific source adapter.
pub fn parse_file_with_source(source: &dyn TokenSource, path: &Path) -> Result<TokenRegistry> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read token file: {}", path.display()))?;

    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_lowercase();

    match extension.as_str() {
        "json" | "yaml" | "yml" => source.parse(&content),
        _ => Err(anyhow::anyhow!(
            "Unsupported file extension: {}. Use .json or .yaml",
            extension
        )),
    }
}

/// Parse a token string (JSON or YAML) by format name.
pub fn parse_string(content: &str, format: &str) -> Result<TokenRegistry> {
    let adapter = DtcgAdapter;
    match format.to_lowercase().as_str() {
        "json" | "yaml" | "yml" => adapter.parse(content),
        _ => Err(anyhow::anyhow!(
            "Unsupported format: {}. Use 'json' or 'yaml'",
            format
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use artx_port_inbound::TokenSource;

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

    #[test]
    fn test_adapter_metadata() {
        let adapter = DtcgAdapter;
        assert_eq!(adapter.name(), "dtcg");
        assert_eq!(adapter.supported_formats(), vec!["json", "yaml", "yml"]);
    }

    #[test]
    fn test_parse_expression_helper() {
        let expr = artx_domain_tokens::expr::expression_parser::parse_value_expression(
            "calc({space.md} + 2)",
        );
        assert!(expr.is_ok(), "Failed to parse expression helper");
    }
}

//! Figma inbound token adapter.
//!
//! Pipeline: `FigmaClient` (transport) fetches the raw `variables/local` (or
//! `/published`) JSON body → `FigmaAdapter::parse` (this crate's `TokenSource`
//! implementation) deserializes it and runs it through [`transform`] →
//! `TokenRegistry` with unresolved `"{path}"` alias references → the existing
//! domain resolver (`TokenRegistry::resolve_aliases`) performs alias/cycle
//! resolution, exactly as the file-based DTCG adapter does. No Figma-specific
//! alias graph is required.
//!
//! Scope so far:
//! - Phase 1: authenticated API client (local/published endpoints), typed
//!   response parsing, redacted error handling.
//! - Phase 2: scope/resolvedType-driven mapping, deterministic name
//!   normalization, alias-to-reference conversion, default-mode value
//!   selection.
//! - Phase 3: multi-mode/theme support via
//!   [`transform::FigmaTransformer::transform_all_modes`] — produces one
//!   complete, independent `TokenRegistry` per theme (e.g. "light"/"dark")
//!   instead of overloading `ResolvedToken::scope` (which is reserved for
//!   viewport/breakpoint rendering; see `transform` module docs for why).
//!   Note: the `TokenSource::parse` contract below can only return a single
//!   registry, so it always uses the collection default mode — multi-mode
//!   fan-out is a caller-level (CLI/config, Phase 4) concern using
//!   `FigmaTransformer` directly.

pub mod client;
pub mod errors;
pub mod transform;
pub mod types;

use anyhow::{Context, Result};
use artx_domain_tokens::TokenRegistry;
use artx_port_inbound::TokenSource;

/// Inbound adapter for Figma variable sources.
///
/// `parse` expects the raw JSON body text returned by the Figma
/// `variables/local` or `variables/published` endpoint (as produced by
/// [`client::FigmaClient`]). Always resolves to each variable's collection
/// default mode; use [`transform::FigmaTransformer`] directly for per-theme
/// registries.
pub struct FigmaAdapter;

impl TokenSource for FigmaAdapter {
    fn parse(&self, input: &str) -> Result<TokenRegistry> {
        let response: types::FigmaVariablesResponse = serde_json::from_str(input)
            .context("failed to parse figma variables API response")?;

        transform::FigmaTransformer::new(&response).transform()
    }

    fn name(&self) -> &'static str {
        "figma"
    }

    fn supported_formats(&self) -> Vec<&'static str> {
        vec!["figma-api"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use artx_port_inbound::TokenSource;

    #[test]
    fn metadata_is_stable() {
        let adapter = FigmaAdapter;
        assert_eq!(adapter.name(), "figma");
        assert_eq!(adapter.supported_formats(), vec!["figma-api"]);
    }

    #[test]
    fn parse_rejects_invalid_json() {
        let adapter = FigmaAdapter;
        let err = adapter
            .parse("not json")
            .expect_err("invalid payload should fail")
            .to_string();

        assert!(err.contains("failed to parse figma variables API response"));
    }

    #[test]
    fn parse_transforms_valid_response() {
        let adapter = FigmaAdapter;
        let payload = r#"{
            "status": 200,
            "error": false,
            "meta": {
                "variableCollections": {},
                "variables": {
                    "VariableID:1": {
                        "id": "VariableID:1",
                        "name": "Colors/Primary",
                        "variableCollectionId": "collection-1",
                        "resolvedType": "COLOR",
                        "scopes": [],
                        "valuesByMode": {
                            "mode-1": {"r": 0.1, "g": 0.2, "b": 0.3, "a": 1.0}
                        }
                    }
                }
            }
        }"#;

        let registry = adapter.parse(payload).expect("valid payload should parse");
        assert_eq!(registry.tokens.len(), 1);
        assert_eq!(registry.tokens[0].path, "colors.primary");
    }
}

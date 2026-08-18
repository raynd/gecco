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
use client::FigmaClient;
use std::collections::HashMap;
use transform::FigmaTransformer;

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

/// Full set of options accepted by `source.figma.*` in `artx.config.yaml`
/// (see the Phase 4 config schema in the integration plan).
#[derive(Debug, Clone, Default)]
pub struct FigmaSourceOptions {
    pub collections: Vec<String>,
    pub scope_filter: Vec<String>,
    pub mode_map: HashMap<String, String>,
    pub published_only: bool,
    /// Figma REST API base URL override (e.g. for a proxy/enterprise
    /// endpoint or test server). Empty string uses
    /// [`client::DEFAULT_BASE_URL`].
    pub base_url: String,

    // ─── Phase 9: agnostic collection discovery ───────────────────────────────
    /// Explicit (scope, domain_type) mappings. When non-empty only variables
    /// matching a listed scope are emitted, assigned the mapped domain type.
    /// Empty means use Phase 1–6 scope-driven defaults.
    pub types: Vec<FigmaTypeMappingOption>,
    /// Name of the collection that provides breakpoint dimension values.
    /// When set, responsive token extraction is enabled for this domain.
    pub breakpoints_from: Option<String>,
    /// Renderer hint: "breakpoint" (default when `breakpoints_from` is set)
    /// or "viewport".
    pub responsive_mode: Option<String>,
}

/// Scope → domain-type mapping entry supplied via `source.figma.types`.
#[derive(Debug, Clone)]
pub struct FigmaTypeMappingOption {
    pub scope: String,
    pub domain_type: String,
}

/// End-to-end pipeline entry point for the CLI/config layer (Phase 4):
/// authenticate + fetch the raw variables payload, then transform it into a
/// single [`TokenRegistry`]. When `mode` is `Some(canonical_name)`, uses
/// [`transform::FigmaTransformer::transform_for_mode`]; otherwise falls back
/// to each variable's collection default mode (equivalent to
/// [`FigmaAdapter::parse`]).
pub fn fetch_and_transform(
    file_key: &str,
    pat_env: &str,
    options: &FigmaSourceOptions,
    mode: Option<&str>,
) -> Result<TokenRegistry> {
    let response = fetch_response(file_key, pat_env, options)?;
    let transformer = build_transformer(&response, options);
    match mode {
        Some(name) => transformer.transform_for_mode(name),
        None => transformer.transform(),
    }
}

/// End-to-end pipeline entry point producing one complete registry per
/// Figma mode/theme (see [`transform::FigmaTransformer::transform_all_modes`]).
/// Falls back to a single `("default", registry)` entry for files with no
/// themed (multi-mode) collections.
pub fn fetch_and_transform_all_modes(
    file_key: &str,
    pat_env: &str,
    options: &FigmaSourceOptions,
) -> Result<Vec<(String, TokenRegistry)>> {
    let response = fetch_response(file_key, pat_env, options)?;
    build_transformer(&response, options).transform_all_modes()
}

/// Fetches and deserializes the raw Figma variables response.
fn fetch_response(
    file_key: &str,
    pat_env: &str,
    options: &FigmaSourceOptions,
) -> Result<types::FigmaVariablesResponse> {
    let client = FigmaClient::from_env_with_base_url(
        file_key.to_string(),
        pat_env,
        options.published_only,
        options.base_url.clone(),
    )
    .context("failed to construct figma client")?;
    let raw = client
        .fetch_variables_raw()
        .context("failed to fetch figma variables")?;
    serde_json::from_str(&raw).context("failed to parse figma variables API response")
}

fn build_transformer<'a>(
    response: &'a types::FigmaVariablesResponse,
    options: &FigmaSourceOptions,
) -> FigmaTransformer<'a> {
    let type_mappings: Vec<(String, String)> = options
        .types
        .iter()
        .map(|t| (t.scope.clone(), t.domain_type.clone()))
        .collect();

    FigmaTransformer::with_options(
        response,
        &options.mode_map,
        &options.collections,
        &options.scope_filter,
    )
    .with_type_mappings(type_mappings)
    .with_breakpoints_from(options.breakpoints_from.clone())
    .with_responsive_mode(options.responsive_mode.clone())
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

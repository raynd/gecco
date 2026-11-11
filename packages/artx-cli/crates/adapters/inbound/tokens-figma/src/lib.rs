//! Fetches Figma variables and transforms them into token registries.
//!
//! Alias references are resolved by [`TokenRegistry::resolve_aliases`].
//! Themes use separate registries; token scopes are reserved for responsive viewports.

pub mod client;
pub mod errors;
pub mod source;
pub mod transform;
pub mod types;
pub mod validation;

pub use source::FigmaTokenLoader;

use anyhow::{Context, Result};
use artx_domain_tokens::TokenRegistry;
use artx_port_inbound::TokenSource;
use client::FigmaClient;
use std::collections::HashMap;
use transform::FigmaTransformer;

/// Parses a raw `variables/local` or `variables/published` JSON response.
///
/// Uses each collection's default mode. Use [`FigmaTransformer`] for per-theme
/// registries.
pub struct FigmaAdapter;

impl TokenSource for FigmaAdapter {
    fn parse(&self, input: &str) -> Result<TokenRegistry> {
        let response: types::FigmaVariablesResponse =
            serde_json::from_str(input).context("failed to parse figma variables API response")?;

        transform::FigmaTransformer::new(&response).transform()
    }

    fn name(&self) -> &'static str {
        "figma"
    }

    fn supported_formats(&self) -> Vec<&'static str> {
        vec!["figma-api"]
    }
}

/// Options for `source.figma.*` in `artx.config.yaml`.
#[derive(Debug, Clone, Default)]
pub struct FigmaSourceOptions {
    /// Collection name allow-list; empty includes all collections.
    pub collections: Vec<String>,
    /// Figma variable scope allow-list; empty includes all scopes.
    pub scope_filter: Vec<String>,
    /// Raw Figma mode names to canonical output names. Unmapped names are
    /// normalized to lowercase kebab-case.
    pub mode_map: HashMap<String, String>,
    /// Use `variables/published` instead of `variables/local`; defaults to false.
    pub published_only: bool,
    /// API base URL override for proxies or tests; empty uses [`client::DEFAULT_BASE_URL`].
    pub base_url: String,

    /// Explicit scope/name-pattern type mappings; only matching variables are emitted.
    /// Empty uses scope-driven defaults. See [`transform::FigmaTypeMapping`].
    pub types: Vec<transform::FigmaTypeMapping>,
}

/// Fetches variables and transforms them into a single [`TokenRegistry`].
///
/// `Some(mode)` selects a canonical theme, falling back to collection defaults
/// where that theme is absent. `None` treats multi-mode collections as responsive
/// viewports: one scope-tagged token per mode with an explicit value. Single-mode
/// collections stay static. Callers must order viewports by the breakpoint contract.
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
        None => transformer.transform_responsive(),
    }
}

/// Fetches one registry per canonical theme via [`FigmaTransformer::transform_all_modes`].
/// Returns a single `("default", registry)` entry when no collection has multiple modes.
pub fn fetch_and_transform_all_modes(
    file_key: &str,
    pat_env: &str,
    options: &FigmaSourceOptions,
) -> Result<Vec<(String, TokenRegistry)>> {
    let response = fetch_response(file_key, pat_env, options)?;
    build_transformer(&response, options).transform_all_modes()
}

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

    let response: types::FigmaVariablesResponse =
        serde_json::from_str(&raw).context("failed to parse figma variables API response")?;
    Ok(response)
}

fn build_transformer<'a>(
    response: &'a types::FigmaVariablesResponse,
    options: &FigmaSourceOptions,
) -> FigmaTransformer<'a> {
    FigmaTransformer::with_options(
        response,
        &options.mode_map,
        &options.collections,
        &options.scope_filter,
    )
    .with_type_mappings(options.types.clone())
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

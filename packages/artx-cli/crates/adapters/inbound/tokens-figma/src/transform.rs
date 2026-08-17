//! Figma variables → normalized token graph transform.
//!
//! ## Type mapping and naming (Phase 2)
//! - scope/resolvedType-driven type mapping (not naming heuristics)
//! - deterministic Figma slash-path → dot-path + kebab-case normalization
//! - `VARIABLE_ALIAS` values are converted to DTCG-style `"{path}"` reference
//!   strings so the existing domain resolver (`TokenRegistry::resolve_aliases`)
//!   performs alias/cycle resolution — no bespoke Figma alias graph needed.
//!
//! Unsupported variable types (e.g. BOOLEAN, generic STRING without a
//! recognized scope) fail loudly with an explicit, actionable error rather
//! than being silently dropped or guessed at.
//!
//! ## Mode/theme handling (Phase 3)
//!
//! `ResolvedToken::scope` is **not** used to carry Figma mode identity (e.g.
//! "Light"/"Dark"). That field is owned by the viewport/breakpoint rendering
//! pipeline (see `artx-adapter-render-css`): renderers key media-query
//! generation off `context.viewports` + `context.breakpoints`, so a mode name
//! like "dark" landing there would either be silently dropped (no matching
//! breakpoint entry) or misrendered as a bogus viewport. Conflating the two
//! concepts would break output parity with the file-based adapter.
//!
//! Instead, mode/theme is handled entirely inside this adapter by producing
//! **one complete, independent [`TokenRegistry`] per mode** via
//! [`FigmaTransformer::transform_for_mode`] / [`FigmaTransformer::transform_all_modes`].
//! Each per-mode registry contains *all* variables: a variable whose owning
//! collection defines the requested mode uses that mode's value; a variable
//! whose collection does not define it (e.g. a single-mode "Spacing"
//! collection) deterministically falls back to that collection's own default
//! mode. This means every produced registry is a fully valid, drop-in
//! replacement for a file-sourced registry — callers (CLI/config layer)
//! decide what to do with multiple registries (e.g. one output domain per
//! theme), with no change required to outbound renderers.
//!
//! An optional `mode_map` (raw Figma mode name → canonical name, e.g.
//! `{"Mode 1": "light"}`) lets callers normalize non-obvious Figma mode
//! naming to stable identifiers; unmapped names fall back to a deterministic
//! kebab-case normalization of the raw name.

use crate::types::{FigmaVariable, FigmaVariablesResponse};
use anyhow::{anyhow, Result};
use artx_domain_tokens::ast::{
    ColorValue, DimensionValue, FontFamilyValue, ResolvedToken, TokenRegistry, TokenType,
    TokenValue,
};
use std::collections::HashMap;

/// Default unit assumed for Figma `FLOAT` variables, which carry no explicit
/// unit metadata over the API.
const DEFAULT_DIMENSION_UNIT: &str = "px";

/// Canonical name used for the single registry produced when a file has no
/// multi-mode (themed) collections at all.
pub const DEFAULT_MODE_NAME: &str = "default";

/// Transforms a raw Figma variables API response into normalized
/// [`TokenRegistry`] instances using the same alias-reference convention as
/// the file-based DTCG adapter.
pub struct FigmaTransformer<'a> {
    response: &'a FigmaVariablesResponse,
    id_to_path: HashMap<String, String>,
    /// mode_id -> canonical mode name, across all collections.
    mode_id_to_canonical: HashMap<String, String>,
}

impl<'a> FigmaTransformer<'a> {
    pub fn new(response: &'a FigmaVariablesResponse) -> Self {
        Self::with_mode_aliases(response, &HashMap::new())
    }

    /// `mode_aliases` maps raw Figma mode names (e.g. `"Mode 1"`) to
    /// canonical output names (e.g. `"light"`). Unmapped mode names are
    /// normalized deterministically (lowercased, kebab-cased).
    pub fn with_mode_aliases(
        response: &'a FigmaVariablesResponse,
        mode_aliases: &HashMap<String, String>,
    ) -> Self {
        let id_to_path = response
            .meta
            .variables
            .iter()
            .map(|(id, variable)| (id.clone(), normalize_path(&variable.name)))
            .collect();

        let mode_id_to_canonical = response
            .meta
            .variable_collections
            .values()
            .flat_map(|collection| collection.modes.iter())
            .map(|mode| {
                let canonical = mode_aliases
                    .get(&mode.name)
                    .cloned()
                    .unwrap_or_else(|| normalize_segment(&mode.name));
                (mode.mode_id.clone(), canonical)
            })
            .collect();

        Self {
            response,
            id_to_path,
            mode_id_to_canonical,
        }
    }

    /// Transform all (non-hidden) variables into a deterministic token
    /// registry using each variable's collection default mode. Equivalent to
    /// `transform_for_mode(DEFAULT_MODE_NAME)` when the file has no themed
    /// (multi-mode) collections.
    pub fn transform(&self) -> Result<TokenRegistry> {
        self.transform_with(|variable| self.default_mode_value(variable))
    }

    /// Names of real theme dimensions in the file: canonical mode names
    /// belonging to collections that define more than one mode (e.g.
    /// `["dark", "light"]`). Collections with only a single mode (e.g.
    /// "Spacing") are not themes and are excluded. Sorted and deduplicated
    /// for determinism. Empty when the file has no themed collections.
    pub fn available_modes(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .response
            .meta
            .variable_collections
            .values()
            .filter(|collection| collection.modes.len() > 1)
            .flat_map(|collection| collection.modes.iter())
            .map(|mode| {
                self.mode_id_to_canonical
                    .get(&mode.mode_id)
                    .cloned()
                    .unwrap_or_else(|| normalize_segment(&mode.name))
            })
            .collect();

        names.sort();
        names.dedup();
        names
    }

    /// Transform all variables for a specific canonical mode name (e.g.
    /// `"dark"`). Variables whose collection does not define a mode with
    /// that canonical name fall back to that collection's own default mode,
    /// so the returned registry is always complete.
    pub fn transform_for_mode(&self, canonical_mode_name: &str) -> Result<TokenRegistry> {
        self.transform_with(|variable| self.mode_value(variable, canonical_mode_name))
    }

    /// Transforms every mode returned by [`Self::available_modes`], paired
    /// with its canonical name. When the file has no themed collections,
    /// returns a single `(DEFAULT_MODE_NAME, registry)` entry equivalent to
    /// [`Self::transform`].
    pub fn transform_all_modes(&self) -> Result<Vec<(String, TokenRegistry)>> {
        let modes = self.available_modes();

        if modes.is_empty() {
            return Ok(vec![(DEFAULT_MODE_NAME.to_string(), self.transform()?)]);
        }

        modes
            .into_iter()
            .map(|mode| {
                let registry = self.transform_for_mode(&mode)?;
                Ok((mode, registry))
            })
            .collect()
    }

    fn transform_with<'v, F>(&'v self, pick_value: F) -> Result<TokenRegistry>
    where
        F: Fn(&'v FigmaVariable) -> Option<&'v serde_json::Value>,
    {
        let mut ids: Vec<&String> = self.response.meta.variables.keys().collect();
        ids.sort();

        let mut tokens = Vec::with_capacity(ids.len());
        for id in ids {
            let variable = &self.response.meta.variables[id];
            if variable.hidden_from_publishing.unwrap_or(false) {
                continue;
            }

            let raw_value = pick_value(variable).ok_or_else(|| {
                anyhow!("variable '{}' has no values for any mode", variable.name)
            })?;

            tokens.push(self.build_token(variable, raw_value)?);
        }

        tokens.sort_by(|a, b| a.path.cmp(&b.path));

        Ok(TokenRegistry {
            tokens,
            metadata: HashMap::new(),
        })
    }

    fn build_token(
        &self,
        variable: &FigmaVariable,
        raw_value: &serde_json::Value,
    ) -> Result<ResolvedToken> {
        let path = normalize_path(&variable.name);
        let name = path
            .rsplit('.')
            .next()
            .unwrap_or(path.as_str())
            .to_string();

        let token_type = map_token_type(&variable.resolved_type, &variable.scopes).ok_or_else(
            || {
                anyhow!(
                    "unsupported figma variable type '{}' (scopes={:?}) for '{}'; \
                     supported: COLOR, FLOAT, STRING+FONT_FAMILY",
                    variable.resolved_type,
                    variable.scopes,
                    variable.name
                )
            },
        )?;

        let value = self.transform_value(raw_value, token_type, variable)?;

        Ok(ResolvedToken {
            path,
            name,
            token_type,
            value,
            // Mode identity is not encoded here — see module docs. Each mode
            // produces its own complete, independent registry instead.
            scope: None,
            description: Some(format!("figma:{}", variable.name)),
        })
    }

    /// Picks the value for a specific canonical mode name, falling back to
    /// the collection's own default mode when that collection does not
    /// define a mode matching `canonical_mode_name` (deterministic fallback
    /// precedence for unmapped modes, e.g. single-mode "Spacing" collections
    /// when transforming the "dark" theme).
    fn mode_value<'v>(
        &self,
        variable: &'v FigmaVariable,
        canonical_mode_name: &str,
    ) -> Option<&'v serde_json::Value> {
        if let Some(collection) = self
            .response
            .meta
            .variable_collections
            .get(&variable.variable_collection_id)
        {
            let matching_mode_id = collection.modes.iter().find_map(|mode| {
                let canonical = self.mode_id_to_canonical.get(&mode.mode_id)?;
                (canonical == canonical_mode_name).then_some(&mode.mode_id)
            });

            if let Some(mode_id) = matching_mode_id {
                if let Some(v) = variable.values_by_mode.get(mode_id) {
                    return Some(v);
                }
            }
        }

        self.default_mode_value(variable)
    }

    /// Picks the value for the collection's default mode, falling back to a
    /// deterministic (lexicographically smallest mode id) choice when the
    /// owning collection cannot be resolved (defensive: collection lookup
    /// failure or a missing default-mode entry). Verified against a live
    /// design system file with real multi-mode collections (e.g. a
    /// "Light"/"Dark" semantic color collection) — the collection path is
    /// the common case; the fallback exists purely as a safety net.
    fn default_mode_value<'v>(&self, variable: &'v FigmaVariable) -> Option<&'v serde_json::Value> {
        if let Some(collection) = self
            .response
            .meta
            .variable_collections
            .get(&variable.variable_collection_id)
        {
            if let Some(v) = variable.values_by_mode.get(&collection.default_mode_id) {
                return Some(v);
            }
        }

        variable
            .values_by_mode
            .iter()
            .min_by(|(a, _), (b, _)| a.cmp(b))
            .map(|(_, v)| v)
    }

    fn transform_value(
        &self,
        raw: &serde_json::Value,
        token_type: TokenType,
        variable: &FigmaVariable,
    ) -> Result<TokenValue> {
        if let Some(alias_path) = self.alias_reference(raw)? {
            // Emit the same "{path}" reference convention used by the
            // file-based adapter so the domain resolver can substitute it.
            return Ok(TokenValue::String(format!("{{{alias_path}}}")));
        }

        match token_type {
            TokenType::Color => parse_color(raw)
                .ok_or_else(|| anyhow!("invalid color value for '{}'", variable.name)),
            TokenType::Dimension => raw
                .as_f64()
                .map(|n| {
                    TokenValue::Dimension(DimensionValue {
                        value: n,
                        unit: DEFAULT_DIMENSION_UNIT.to_string(),
                    })
                })
                .ok_or_else(|| anyhow!("invalid numeric value for '{}'", variable.name)),
            TokenType::FontFamily => raw
                .as_str()
                .map(|s| TokenValue::FontFamily(FontFamilyValue::Single(s.to_string())))
                .ok_or_else(|| anyhow!("invalid font family value for '{}'", variable.name)),
            other => Err(anyhow!(
                "internal error: unexpected mapped token type {:?} for '{}'",
                other,
                variable.name
            )),
        }
    }

    /// Detects `{"type":"VARIABLE_ALIAS","id":"..."}` values and resolves the
    /// alias target id to its normalized path.
    fn alias_reference(&self, raw: &serde_json::Value) -> Result<Option<String>> {
        let Some(obj) = raw.as_object() else {
            return Ok(None);
        };
        let Some(kind) = obj.get("type").and_then(|v| v.as_str()) else {
            return Ok(None);
        };
        if kind != "VARIABLE_ALIAS" {
            return Ok(None);
        }

        let id = obj
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("variable alias value missing 'id' field"))?;

        let path = self
            .id_to_path
            .get(id)
            .cloned()
            .ok_or_else(|| anyhow!("alias target '{}' not found in fetched variable set", id))?;

        Ok(Some(path))
    }
}

/// Maps a Figma `resolvedType` + `scopes` pair to a domain [`TokenType`].
///
/// Scope is the authoritative signal per the integration plan — naming
/// heuristics are intentionally not used.
fn map_token_type(resolved_type: &str, scopes: &[String]) -> Option<TokenType> {
    match resolved_type {
        "COLOR" => Some(TokenType::Color),
        "FLOAT" => Some(TokenType::Dimension),
        "STRING" if scopes.iter().any(|s| s == "FONT_FAMILY") => Some(TokenType::FontFamily),
        _ => None,
    }
}

/// Parses a Figma `{r,g,b,a}` (0..1 float) color object into a domain
/// [`TokenValue::Color`].
fn parse_color(raw: &serde_json::Value) -> Option<TokenValue> {
    let obj = raw.as_object()?;
    let r = obj.get("r")?.as_f64()?;
    let g = obj.get("g")?.as_f64()?;
    let b = obj.get("b")?.as_f64()?;
    let a = obj.get("a").and_then(|v| v.as_f64());

    Some(TokenValue::Color(ColorValue::Object {
        color_space: "srgb".to_string(),
        components: [r, g, b],
        alpha: a,
        hex: None,
    }))
}

/// Normalizes a Figma slash-separated variable name (e.g. `Colors/Primary
/// Base`) into a stable dot-path with kebab-case segments (e.g.
/// `colors.primary-base`).
fn normalize_path(name: &str) -> String {
    name.split('/')
        .map(normalize_segment)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(".")
}

fn normalize_segment(segment: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;

    for ch in segment.trim().chars() {
        if ch.is_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }

    while out.ends_with('-') {
        out.pop();
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{FigmaMode, FigmaVariableCollection};
    use serde_json::json;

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
                variables: variables.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
            },
        }
    }

    #[test]
    fn normalizes_slash_path_to_dotted_kebab_case() {
        assert_eq!(normalize_path("Colors/Primary Base"), "colors.primary-base");
        assert_eq!(normalize_path("spacing/sm"), "spacing.sm");
        assert_eq!(normalize_path("Font/Family_Sans"), "font.family-sans");
    }

    #[test]
    fn maps_color_variable() {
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
                    vec![("mode-1", json!({"r": 0.2, "g": 0.4, "b": 0.6, "a": 1.0}))],
                ),
            )],
        );

        let registry = FigmaTransformer::new(&resp).transform().unwrap();
        assert_eq!(registry.tokens.len(), 1);
        let token = &registry.tokens[0];
        assert_eq!(token.path, "colors.primary");
        assert_eq!(token.token_type, TokenType::Color);
        match &token.value {
            TokenValue::Color(ColorValue::Object { components, .. }) => {
                assert_eq!(components, &[0.2, 0.4, 0.6]);
            }
            other => panic!("expected color value, got {:?}", other),
        }
    }

    #[test]
    fn maps_float_with_font_size_scope_to_dimension() {
        let resp = response(
            vec![],
            vec![(
                "VariableID:2",
                variable(
                    "VariableID:2",
                    "Typography/Body Size",
                    "FLOAT",
                    &["FONT_SIZE"],
                    "collection-1",
                    vec![("mode-1", json!(16.0))],
                ),
            )],
        );

        let registry = FigmaTransformer::new(&resp).transform().unwrap();
        let token = &registry.tokens[0];
        assert_eq!(token.token_type, TokenType::Dimension);
        match &token.value {
            TokenValue::Dimension(d) => {
                assert_eq!(d.value, 16.0);
                assert_eq!(d.unit, "px");
            }
            other => panic!("expected dimension value, got {:?}", other),
        }
    }

    #[test]
    fn maps_string_font_family_scope() {
        let resp = response(
            vec![],
            vec![(
                "VariableID:3",
                variable(
                    "VariableID:3",
                    "Font/Family",
                    "STRING",
                    &["FONT_FAMILY"],
                    "collection-1",
                    vec![("mode-1", json!("Inter"))],
                ),
            )],
        );

        let registry = FigmaTransformer::new(&resp).transform().unwrap();
        let token = &registry.tokens[0];
        assert_eq!(token.token_type, TokenType::FontFamily);
        match &token.value {
            TokenValue::FontFamily(FontFamilyValue::Single(s)) => assert_eq!(s, "Inter"),
            other => panic!("expected font family value, got {:?}", other),
        }
    }

    #[test]
    fn rejects_boolean_variables_explicitly() {
        let resp = response(
            vec![],
            vec![(
                "VariableID:4",
                variable(
                    "VariableID:4",
                    "Flags/Enabled",
                    "BOOLEAN",
                    &[],
                    "collection-1",
                    vec![("mode-1", json!(true))],
                ),
            )],
        );

        let err = FigmaTransformer::new(&resp).transform().unwrap_err().to_string();
        assert!(err.contains("unsupported figma variable type"));
        assert!(err.contains("BOOLEAN"));
    }

    #[test]
    fn rejects_string_without_recognized_scope() {
        let resp = response(
            vec![],
            vec![(
                "VariableID:5",
                variable(
                    "VariableID:5",
                    "Meta/Description",
                    "STRING",
                    &[],
                    "collection-1",
                    vec![("mode-1", json!("hello"))],
                ),
            )],
        );

        let err = FigmaTransformer::new(&resp).transform().unwrap_err().to_string();
        assert!(err.contains("unsupported figma variable type"));
    }

    #[test]
    fn converts_variable_alias_to_reference_string() {
        let resp = response(
            vec![],
            vec![
                (
                    "VariableID:base",
                    variable(
                        "VariableID:base",
                        "Colors/Base Blue",
                        "COLOR",
                        &[],
                        "collection-1",
                        vec![("mode-1", json!({"r": 0.0, "g": 0.4, "b": 1.0, "a": 1.0}))],
                    ),
                ),
                (
                    "VariableID:alias",
                    variable(
                        "VariableID:alias",
                        "Colors/Primary",
                        "COLOR",
                        &[],
                        "collection-1",
                        vec![(
                            "mode-1",
                            json!({"type": "VARIABLE_ALIAS", "id": "VariableID:base"}),
                        )],
                    ),
                ),
            ],
        );

        let registry = FigmaTransformer::new(&resp).transform().unwrap();
        let alias_token = registry
            .tokens
            .iter()
            .find(|t| t.path == "colors.primary")
            .unwrap();

        match &alias_token.value {
            TokenValue::String(s) => assert_eq!(s, "{colors.base-blue}"),
            other => panic!("expected alias reference string, got {:?}", other),
        }
    }

    #[test]
    fn alias_to_missing_target_fails_with_context() {
        let resp = response(
            vec![],
            vec![(
                "VariableID:alias",
                variable(
                    "VariableID:alias",
                    "Colors/Primary",
                    "COLOR",
                    &[],
                    "collection-1",
                    vec![(
                        "mode-1",
                        json!({"type": "VARIABLE_ALIAS", "id": "VariableID:missing"}),
                    )],
                ),
            )],
        );

        let err = FigmaTransformer::new(&resp).transform().unwrap_err().to_string();
        assert!(err.contains("not found in fetched variable set"));
        assert!(err.contains("VariableID:missing"));
    }

    #[test]
    fn uses_collection_default_mode_when_available() {
        let resp = response(
            vec![(
                "collection-1",
                collection("collection-1", "mode-dark", &[("mode-light", "Light"), ("mode-dark", "Dark")]),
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
                        ("mode-light", json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0})),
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

    /// Mirrors the real "Color Semantic" collection structure observed in a
    /// live design system file (defaultModeId pointing at "Light", a second
    /// "Dark" mode present but not yet transformed — full multi-mode support
    /// is a later increment; this test locks in today's single-mode
    /// behavior against realistic shape).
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

    /// End-to-end: transformed output feeds directly into the domain's
    /// existing alias resolver, which must detect circular alias chains
    /// sourced from Figma the same way it does for file-based tokens.
    #[test]
    fn circular_alias_chain_is_caught_by_domain_resolver() {
        let resp = response(
            vec![],
            vec![
                (
                    "VariableID:a",
                    variable(
                        "VariableID:a",
                        "Colors/A",
                        "COLOR",
                        &[],
                        "collection-1",
                        vec![(
                            "mode-1",
                            json!({"type": "VARIABLE_ALIAS", "id": "VariableID:b"}),
                        )],
                    ),
                ),
                (
                    "VariableID:b",
                    variable(
                        "VariableID:b",
                        "Colors/B",
                        "COLOR",
                        &[],
                        "collection-1",
                        vec![(
                            "mode-1",
                            json!({"type": "VARIABLE_ALIAS", "id": "VariableID:a"}),
                        )],
                    ),
                ),
            ],
        );

        let mut registry = FigmaTransformer::new(&resp).transform().unwrap();
        let err = registry
            .resolve_aliases()
            .expect_err("circular alias chain must be rejected");
        assert!(
            err.to_string().contains("Circular"),
            "expected circular reference error, got: {}",
            err
        );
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
                            ("mode-light", json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0})),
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
                            ("mode-light", json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0})),
                            ("mode-dark", json!({"r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0})),
                        ],
                    ),
                ),
            ],
        );

        let transformer = FigmaTransformer::new(&resp);

        let dark = transformer.transform_for_mode("dark").unwrap();
        let dark_color = dark.tokens.iter().find(|t| t.path == "colors.surface").unwrap();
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
        let light_color = light.tokens.iter().find(|t| t.path == "colors.surface").unwrap();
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
                        ("mode-light", json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0})),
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
}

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
//! For **light/dark theming**, `ResolvedToken::scope` is **not** used.
//! Instead, each theme produces its own complete, independent [`TokenRegistry`]
//! via [`FigmaTransformer::transform_for_mode`] /
//! [`FigmaTransformer::transform_all_modes`]. Callers (CLI/config layer) decide
//! what to do with multiple registries (e.g. one output domain per theme).
//!
//! ## Responsive / breakpoint handling (Phase 9.3)
//!
//! For **responsive domains** (typography, spacing, breakpoints), Figma encodes
//! per-breakpoint values as separate modes in the variable's collection (e.g.
//! modes "VPS", "VPM", "VPL"). This mirrors the DTCG resolver model used by
//! file-based responsive domains, where each viewport context yields a separate
//! token set. The Figma adapter synthesises the same structure:
//!
//! - When `breakpoints_from` is configured, `transform_with` detects a
//!   multi-mode collection and fans out **one [`ResolvedToken`] per mode**,
//!   each tagged with `scope = Some(canonical_breakpoint_label)`.
//! - The render pipeline (`project_registry_tokens` → CSS renderer) maps
//!   `scope = Some("vpm")` to `RenderScope::Responsive { viewport: "vpm" }`,
//!   producing per-viewport CSS custom properties and media queries — identical
//!   output to the DTCG resolver path.
//! - Collections with a single mode are treated as static (scope = None):
//!   no per-breakpoint variation, same as non-responsive file-based tokens.
//! - `mode_map` normalises raw Figma mode names (e.g. `"Mobile base"`) to
//!   canonical breakpoint labels (e.g. `"vps"`) for alignment with the
//!   breakpoints declared in `source.breakpoints`.
//!
//! ## Agnostic collection discovery (Phase 9.1–9.2)
//!
//! `source.figma.collection` / `source.figma.collections` name the Figma
//! collections to emit. Discovery is fuzzy: exact name match first, then
//! normalised (case-insensitive, symbols-stripped) match.
//! `source.figma.types` provides explicit scope → domain-type mappings;
//! variables not matching any listed scope are silently skipped.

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

/// Maximum alias-chain depth followed when inlining a filtered-out alias
/// target's literal value (see `transform_value`). Bounds recursion so a
/// (malformed or malicious) alias cycle among filtered-out variables fails
/// loudly instead of overflowing the stack.
const MAX_ALIAS_DEPTH: usize = 32;

/// Transforms a raw Figma variables API response into normalized
/// [`TokenRegistry`] instances using the same alias-reference convention as
/// the file-based DTCG adapter.
pub struct FigmaTransformer<'a> {
    response: &'a FigmaVariablesResponse,
    id_to_path: HashMap<String, String>,
    /// mode_id -> canonical mode name, across all collections.
    mode_id_to_canonical: HashMap<String, String>,
    /// Optional allow-list of variable collection names; empty means "all".
    collections: Vec<String>,
    /// Optional allow-list of Figma variable scopes; empty means "all".
    scope_filter: Vec<String>,
    // ─── Phase 9 ──────────────────────────────────────────────────────────────
    /// Explicit (scope, domain_type) mappings. When non-empty, only variables
    /// whose scope matches are emitted; they override the Phase 1–6 defaults.
    type_mappings: Vec<(String, String)>,
    /// Name of the collection that supplies breakpoint dimension values.
    breakpoints_from: Option<String>,
    /// Renderer hint for responsive tokens ("breakpoint" or "viewport").
    responsive_mode: Option<String>,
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
        Self::with_options(response, mode_aliases, &[], &[])
    }

    /// Full constructor: `mode_aliases` as in [`Self::with_mode_aliases`];
    /// `collections` is an optional allow-list of variable collection names
    /// (empty means all collections); `scope_filter` is an optional
    /// allow-list of Figma variable scopes (empty means all scopes). This
    /// matches the `source.figma.collections` / `source.figma.scope_filter`
    /// config schema.
    pub fn with_options(
        response: &'a FigmaVariablesResponse,
        mode_aliases: &HashMap<String, String>,
        collections: &[String],
        scope_filter: &[String],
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
            collections: collections.to_vec(),
            scope_filter: scope_filter.to_vec(),
            type_mappings: Vec::new(),
            breakpoints_from: None,
            responsive_mode: None,
        }
    }

    // ─── Phase 9 builder methods ─────────────────────────────────────────────

    /// Set explicit scope → domain-type mappings (Phase 9). Replaces the
    /// Phase 1–6 scope-driven defaults when non-empty.
    pub fn with_type_mappings(mut self, mappings: Vec<(String, String)>) -> Self {
        self.type_mappings = mappings;
        self
    }

    /// Set the name of the Figma collection that provides breakpoint values
    /// (Phase 9). When set, this domain's variables become responsive tokens.
    pub fn with_breakpoints_from(mut self, collection_name: Option<String>) -> Self {
        self.breakpoints_from = collection_name;
        self
    }

    /// Set the responsive-mode renderer hint (Phase 9).
    pub fn with_responsive_mode(mut self, mode: Option<String>) -> Self {
        self.responsive_mode = mode;
        self
    }

    /// Whether `variable` passes the configured `collections`/`scope_filter`
    /// allow-lists (empty allow-list means "no restriction").
    fn passes_filters(&self, variable: &FigmaVariable) -> bool {
        if !self.collections.is_empty() {
            let collection_name = self
                .response
                .meta
                .variable_collections
                .get(&variable.variable_collection_id)
                .map(|c| c.name.as_str());
            if !collection_name.is_some_and(|name| self.collections.iter().any(|c| c == name)) {
                return false;
            }
        }

        if !self.scope_filter.is_empty()
            && !variable
                .scopes
                .iter()
                .any(|scope| self.scope_filter.iter().any(|allowed| allowed == scope))
        {
            return false;
        }

        true
    }

    // ─── Phase 9: collection discovery & type resolution ─────────────────────

    /// Normalize a string for fuzzy collection-name matching: lowercase,
    /// strip non-alphanumeric characters.
    fn normalize_name(s: &str) -> String {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .map(|c| c.to_ascii_lowercase())
            .collect()
    }

    /// Find a variable collection by name. Tries exact match first; falls
    /// back to normalized (case-insensitive, symbols-stripped) match.
    /// Returns the collection id if found.
    pub fn find_collection_id_by_name(&self, name: &str) -> Option<String> {
        let collections = &self.response.meta.variable_collections;

        // Exact match
        if let Some((id, _)) = collections.iter().find(|(_, c)| c.name == name) {
            return Some(id.clone());
        }

        // Fuzzy: normalize both sides
        let normalized = Self::normalize_name(name);
        collections
            .iter()
            .find(|(_, c)| Self::normalize_name(&c.name) == normalized)
            .map(|(id, _)| id.clone())
    }

    /// Resolve the `TokenType` for a variable, honouring the Phase 9
    /// `type_mappings` when non-empty. Falls back to the Phase 1–6
    /// scope-driven defaults when `type_mappings` is empty.
    fn resolve_token_type(&self, variable: &FigmaVariable) -> Option<TokenType> {
        if !self.type_mappings.is_empty() {
            // Only emit variables whose scope appears in the mappings list.
            // `ALL_SCOPES` in Figma is a wildcard meaning the variable is
            // usable in any context — match it against the first mapping
            // whose resolved type is compatible.
            let has_all_scopes = variable.scopes.iter().any(|s| s == "ALL_SCOPES");
            for (scope, domain_type) in &self.type_mappings {
                let scope_matches = has_all_scopes
                    || variable.scopes.iter().any(|s| s == scope);
                if scope_matches {
                    // For ALL_SCOPES variables, only match if the resolved type
                    // is compatible with the requested domain_type.
                    if has_all_scopes && !resolved_type_compatible(&variable.resolved_type, domain_type) {
                        continue;
                    }
                    return domain_type_to_token_type(domain_type);
                }
            }
            return None; // variable not in explicit mapping list → skip
        }

        // Phase 1–6 defaults
        map_token_type(&variable.resolved_type, &variable.scopes)
    }

    /// Extract ordered breakpoint (name, value_px) pairs from the collection
    /// identified by `self.breakpoints_from`. Returns an empty vec if no
    /// `breakpoints_from` collection is configured or cannot be found.
    ///
    /// Values are sorted ascending by numeric value so the produced
    /// responsive dimension list is deterministically ordered.
    pub fn extract_breakpoints(&self) -> Vec<(String, f64)> {
        let collection_name = match &self.breakpoints_from {
            Some(n) => n,
            None => return Vec::new(),
        };

        let collection_id = match self.find_collection_id_by_name(collection_name) {
            Some(id) => id,
            None => return Vec::new(),
        };

        let mut breakpoints: Vec<(String, f64)> = self
            .response
            .meta
            .variables
            .values()
            .filter(|v| v.variable_collection_id == collection_id)
            .filter_map(|v| {
                // Use the first/default mode value
                let raw = self.default_mode_value(v)?;
                let px = raw.as_f64()?;
                // Normalize the variable name to a clean label:
                // "breakpoint/VPXS" → "vpxs", "VPM" → "vpm"
                let label = normalize_segment(v.name.split('/').last().unwrap_or(&v.name));
                Some((label, px))
            })
            .collect();

        breakpoints.sort_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        breakpoints
    }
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
            if !self.passes_filters(variable) {
                continue;
            }
            // Phase 9: when explicit type_mappings are set, skip variables
            // whose scope doesn't appear in the list (instead of erroring).
            if !self.type_mappings.is_empty()
                && self.resolve_token_type(variable).is_none()
            {
                continue;
            }

            // Phase 9.3: responsive fan-out.
            // When `breakpoints_from` is configured this domain is responsive:
            // the variable's collection modes correspond to viewport breakpoints.
            // We emit one `ResolvedToken` per mode, each tagged with
            // `scope = Some(breakpoint_label)`, mirroring exactly what the
            // DTCG resolver produces for file-based responsive domains.
            if self.breakpoints_from.is_some() {
                let breakpoint_tokens =
                    self.build_responsive_tokens(variable, &pick_value)?;
                tokens.extend(breakpoint_tokens);
            } else {
                let raw_value = pick_value(variable).ok_or_else(|| {
                    anyhow!("variable '{}' has no values for any mode", variable.name)
                })?;
                tokens.push(self.build_token(variable, raw_value, &pick_value, None)?);
            }
        }

        tokens.sort_by(|a, b| {
            // Sort by path first, then by scope so all viewports for a token
            // are adjacent and in a deterministic order.
            a.path.cmp(&b.path).then_with(|| {
                a.scope
                    .as_deref()
                    .unwrap_or("")
                    .cmp(b.scope.as_deref().unwrap_or(""))
            })
        });

        Ok(TokenRegistry {
            tokens,
            metadata: HashMap::new(),
        })
    }

    /// Emit one [`ResolvedToken`] per mode in the variable's owning collection,
    /// each tagged with `scope = Some(breakpoint_label)`.
    ///
    /// This mirrors the DTCG resolver model: for each viewport context the
    /// resolver produces a token with `scope = Some("vpm")`; the Figma adapter
    /// achieves the same by treating each mode as a viewport context.
    ///
    /// Mode → breakpoint-label resolution:
    /// 1. `mode_map` (raw Figma mode name → canonical label, e.g. "VPS" → "vps")
    /// 2. Normalized raw mode name (lowercased, kebab-cased) as fallback
    ///
    /// Variables whose collection has only one mode are treated as non-responsive
    /// (scope = None): a single mode means no per-breakpoint variation exists.
    fn build_responsive_tokens<'v, F>(
        &'v self,
        variable: &'v FigmaVariable,
        pick_value: &F,
    ) -> Result<Vec<ResolvedToken>>
    where
        F: Fn(&'v FigmaVariable) -> Option<&'v serde_json::Value>,
    {
        let collection = self
            .response
            .meta
            .variable_collections
            .get(&variable.variable_collection_id);

        let modes: Vec<(String, String)> = match collection {
            Some(c) if c.modes.len() > 1 => c
                .modes
                .iter()
                .map(|m| {
                    let canonical = self
                        .mode_id_to_canonical
                        .get(&m.mode_id)
                        .cloned()
                        .unwrap_or_else(|| normalize_segment(&m.name));
                    (m.mode_id.clone(), canonical)
                })
                .collect(),
            // Single-mode collection → treat as static (no viewport variation).
            _ => {
                let raw_value = pick_value(variable).ok_or_else(|| {
                    anyhow!("variable '{}' has no values for any mode", variable.name)
                })?;
                return Ok(vec![
                    self.build_token(variable, raw_value, pick_value, None)?
                ]);
            }
        };

        let mut result = Vec::with_capacity(modes.len());
        for (mode_id, canonical_mode) in modes {
            let raw_value = variable
                .values_by_mode
                .get(&mode_id)
                .ok_or_else(|| {
                    anyhow!(
                        "variable '{}' has no value for mode '{}' (id: {})",
                        variable.name,
                        canonical_mode,
                        mode_id
                    )
                })?;
            result.push(self.build_token(
                variable,
                raw_value,
                pick_value,
                Some(canonical_mode),
            )?);
        }

        Ok(result)
    }

    fn build_token<F>(
        &self,
        variable: &FigmaVariable,
        raw_value: &serde_json::Value,
        pick_value: &F,
        scope: Option<String>,
    ) -> Result<ResolvedToken>
    where
        F: Fn(&'a FigmaVariable) -> Option<&'a serde_json::Value>,
    {
        let path = normalize_path(&variable.name);
        let name = path
            .rsplit('.')
            .next()
            .unwrap_or(path.as_str())
            .to_string();

        let token_type = self.resolve_token_type(variable).ok_or_else(|| {
            anyhow!(
                "unsupported figma variable type '{}' (scopes={:?}) for '{}'; \
                 supported: COLOR, FLOAT, STRING+FONT_FAMILY",
                variable.resolved_type,
                variable.scopes,
                variable.name
            )
        })?;

        let value = self.transform_value(raw_value, token_type, variable, pick_value, 0)?;

        Ok(ResolvedToken {
            path,
            name,
            token_type,
            value,
            // `scope` carries the breakpoint/viewport label for responsive tokens
            // (e.g. Some("vpm")) or None for static tokens. The render pipeline
            // (project_registry_tokens → CSS renderer) maps Some(label) to
            // RenderScope::Responsive { viewport: label }, exactly as the DTCG
            // resolver does for file-based responsive domains.
            scope,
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

    fn transform_value<F>(
        &self,
        raw: &serde_json::Value,
        token_type: TokenType,
        variable: &FigmaVariable,
        pick_value: &F,
        depth: usize,
    ) -> Result<TokenValue>
    where
        F: Fn(&'a FigmaVariable) -> Option<&'a serde_json::Value>,
    {
        if let Some((target_id, alias_path)) = self.alias_target(raw)? {
            let target_variable = self.response.meta.variables.get(&target_id);

            // If the alias target is excluded by the configured
            // collections/scope_filter allow-list, it will never be emitted
            // as its own token in this registry: leaving a "{path}"
            // reference to it would either dangle (resolver error) or, if
            // multiple filtered-out variables normalize to colliding names,
            // silently produce wrong values. Inline the target's own
            // (recursively resolved) literal value instead, preserving
            // correctness while still deduplicating identical chains.
            if let Some(target_variable) = target_variable {
                if !self.passes_filters(target_variable) {
                    if depth > MAX_ALIAS_DEPTH {
                        return Err(anyhow!(
                            "alias chain from '{}' exceeds max depth {} (possible cycle)",
                            variable.name,
                            MAX_ALIAS_DEPTH
                        ));
                    }

                    let target_raw = pick_value(target_variable).ok_or_else(|| {
                        anyhow!(
                            "alias target '{}' (referenced by '{}') has no values for any mode",
                            target_variable.name,
                            variable.name
                        )
                    })?;

                    return self.transform_value(
                        target_raw,
                        token_type,
                        target_variable,
                        pick_value,
                        depth + 1,
                    );
                }
            }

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
    /// alias target id to its (raw variable id, normalized path) pair.
    fn alias_target(&self, raw: &serde_json::Value) -> Result<Option<(String, String)>> {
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

        Ok(Some((id.to_string(), path)))
    }
}

/// Maps a Figma `resolvedType` + `scopes` pair to a domain [`TokenType`].
///
/// Scope is the authoritative signal per the integration plan — naming
/// heuristics are intentionally not used.
///
/// `ALL_SCOPES` is treated as a Figma wildcard: for STRING variables with
/// `ALL_SCOPES`, we fall back to `FontFamily` since that is the only
/// supported STRING sub-type; callers that want finer control should use
/// `type_mappings` to specify the intended `domain_type` explicitly.
fn map_token_type(resolved_type: &str, scopes: &[String]) -> Option<TokenType> {
    let has_all_scopes = scopes.iter().any(|s| s == "ALL_SCOPES");
    match resolved_type {
        "COLOR" => Some(TokenType::Color),
        "FLOAT" => Some(TokenType::Dimension),
        "STRING" if has_all_scopes || scopes.iter().any(|s| s == "FONT_FAMILY") => {
            Some(TokenType::FontFamily)
        }
        _ => None,
    }
}

/// Returns `true` when a Figma `resolved_type` is compatible with a
/// requested `domain_type`. Used when a variable has `ALL_SCOPES` (wildcard)
/// to avoid matching e.g. a COLOR variable to a `"fontSize"` domain_type.
fn resolved_type_compatible(resolved_type: &str, domain_type: &str) -> bool {
    match domain_type {
        "color" => resolved_type == "COLOR",
        "fontFamily" => resolved_type == "STRING",
        // All numeric types map to FLOAT
        _ => resolved_type == "FLOAT",
    }
}

/// Maps a Phase 9 `domain_type` string (from `source.figma.types[].domain_type`)
/// to the corresponding [`TokenType`].
///
/// Supported domain types and their DTCG equivalents:
/// - `"color"` → `TokenType::Color`
/// - `"fontSize"`, `"spacing"`, `"dimension"`, `"borderRadius"`, `"viewport"` → `TokenType::Dimension`
/// - `"fontFamily"` → `TokenType::FontFamily`
fn domain_type_to_token_type(domain_type: &str) -> Option<TokenType> {
    match domain_type {
        "color" => Some(TokenType::Color),
        "fontSize" | "spacing" | "dimension" | "borderRadius" | "lineHeight"
        | "letterSpacing" | "viewport" => Some(TokenType::Dimension),
        "fontFamily" => Some(TokenType::FontFamily),
        _ => None,
    }
}

/// Parses a Figma `{r,g,b,a}` (0..1 float) color object into a domain
/// [`TokenValue::Color`].
///
/// Also computes a `#rrggbb`/`#rrggbbaa` hex string: the CSS renderer (see
/// `artx-domain-tokens::ast::render::project_registry_tokens`) only reads
/// `ColorValue::Object.hex`, ignoring `components`/`color_space` — so a
/// color without a computed hex silently renders as an empty CSS value.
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
        hex: Some(to_hex(r, g, b, a)),
    }))
}

/// Converts 0..1 float RGB(A) components into a `#rrggbb` (or `#rrggbbaa`
/// when alpha is present and not fully opaque) hex string.
fn to_hex(r: f64, g: f64, b: f64, a: Option<f64>) -> String {
    let to_byte = |c: f64| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    let (r, g, b) = (to_byte(r), to_byte(g), to_byte(b));

    match a {
        Some(alpha) if alpha < 1.0 => {
            format!("#{:02x}{:02x}{:02x}{:02x}", r, g, b, to_byte(alpha))
        }
        _ => format!("#{:02x}{:02x}{:02x}", r, g, b),
    }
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
    fn color_variable_computes_hex_for_css_rendering() {
        // The CSS renderer only reads ColorValue::Object.hex (not
        // components/color_space), so a missing hex silently renders as an
        // empty custom-property value. Verify it's always populated.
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
                    vec![("mode-1", json!({"r": 1.0, "g": 0.0, "b": 0.0, "a": 1.0}))],
                ),
            )],
        );

        let registry = FigmaTransformer::new(&resp).transform().unwrap();
        match &registry.tokens[0].value {
            TokenValue::Color(ColorValue::Object { hex, .. }) => {
                assert_eq!(hex.as_deref(), Some("#ff0000"));
            }
            other => panic!("expected color value, got {:?}", other),
        }
    }

    #[test]
    fn color_variable_with_alpha_computes_eight_digit_hex() {
        let resp = response(
            vec![],
            vec![(
                "VariableID:1",
                variable(
                    "VariableID:1",
                    "Colors/Overlay",
                    "COLOR",
                    &[],
                    "collection-1",
                    vec![("mode-1", json!({"r": 0.0, "g": 0.0, "b": 0.0, "a": 0.5}))],
                ),
            )],
        );

        let registry = FigmaTransformer::new(&resp).transform().unwrap();
        match &registry.tokens[0].value {
            TokenValue::Color(ColorValue::Object { hex, .. }) => {
                assert_eq!(hex.as_deref(), Some("#00000080"));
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

        let transformer = FigmaTransformer::with_options(
            &resp,
            &HashMap::new(),
            &["Colors".to_string()],
            &[],
        );
        let registry = transformer.transform().unwrap();
        assert_eq!(registry.tokens.len(), 1);
        assert_eq!(registry.tokens[0].path, "colors.primary");
    }

    /// Regression test for a real bug found while wiring the
    /// `examples/storybook-figma` parity example: when a `collections`
    /// allow-list keeps a semantic variable but drops its alias target's
    /// primitive collection (a legitimate config, since the target
    /// collection may contain many other unwanted variables), the alias
    /// must not be emitted as a dangling/colliding `"{path}"` reference.
    /// Instead the target's literal value should be inlined.
    #[test]
    fn alias_to_filtered_out_collection_inlines_literal_value() {
        let semantic = {
            let mut c = collection("collection-semantic", "mode-1", &[("mode-1", "Default")]);
            c.name = "Semantic".to_string();
            c
        };
        let primitives = {
            let mut c = collection("collection-primitives", "mode-1", &[("mode-1", "Default")]);
            c.name = "Primitives".to_string();
            c
        };

        let resp = response(
            vec![
                ("collection-semantic", semantic),
                ("collection-primitives", primitives),
            ],
            vec![
                (
                    "VariableID:semantic-bg",
                    variable(
                        "VariableID:semantic-bg",
                        "color/background",
                        "COLOR",
                        &[],
                        "collection-semantic",
                        vec![(
                            "mode-1",
                            json!({"type": "VARIABLE_ALIAS", "id": "VariableID:primitive-white"}),
                        )],
                    ),
                ),
                (
                    "VariableID:primitive-white",
                    variable(
                        "VariableID:primitive-white",
                        // Deliberately normalizes to the same last path
                        // segment ("white") as another filtered-out
                        // primitive would in the real Figma file, so a
                        // dangling/duplicated reference would silently
                        // collide; inlining avoids that entirely.
                        "white",
                        "COLOR",
                        &[],
                        "collection-primitives",
                        vec![("mode-1", json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0}))],
                    ),
                ),
            ],
        );

        // Only "Semantic" is allow-listed: "Primitives" (the alias target's
        // collection) is intentionally excluded from the output registry.
        let transformer = FigmaTransformer::with_options(
            &resp,
            &HashMap::new(),
            &["Semantic".to_string()],
            &[],
        );
        let registry = transformer.transform().unwrap();

        assert_eq!(registry.tokens.len(), 1, "primitive must not leak into output");
        let token = &registry.tokens[0];
        assert_eq!(token.path, "color.background");
        match &token.value {
            TokenValue::Color(ColorValue::Object { hex, .. }) => {
                assert_eq!(hex.as_deref(), Some("#ffffff"));
            }
            other => panic!("expected inlined literal color, got {other:?}"),
        }
    }

    #[test]
    fn scope_filter_restricts_to_matching_scopes() {
        let coll = collection("collection-1", "mode-1", &[("mode-1", "Default")]);
        let resp = response(
            vec![("collection-1", coll)],
            vec![
                (
                    "VariableID:gap",
                    variable(
                        "VariableID:gap",
                        "Spacing/Gap",
                        "FLOAT",
                        &["GAP"],
                        "collection-1",
                        vec![("mode-1", json!(8.0))],
                    ),
                ),
                (
                    "VariableID:font-size",
                    variable(
                        "VariableID:font-size",
                        "Typography/Font Size",
                        "FLOAT",
                        &["FONT_SIZE"],
                        "collection-1",
                        vec![("mode-1", json!(16.0))],
                    ),
                ),
            ],
        );

        let transformer = FigmaTransformer::with_options(
            &resp,
            &HashMap::new(),
            &[],
            &["FONT_SIZE".to_string()],
        );
        let registry = transformer.transform().unwrap();
        assert_eq!(registry.tokens.len(), 1);
        assert_eq!(registry.tokens[0].path, "typography.font-size");
    }

    // ─── Phase 9 tests ───────────────────────────────────────────────────────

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
        // Normalized: "colorprimitives" matches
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
    fn type_mappings_filter_by_scope() {
        let mut col = collection("col-1", "mode-1", &[("mode-1", "Default")]);
        col.name = "Spacing".to_string();
        let resp = response(
            vec![("col-1", col)],
            vec![
                (
                    "v1",
                    variable("v1", "spacing/sm", "FLOAT", &["GAP"], "col-1",
                        vec![("mode-1", json!(8.0))]),
                ),
                (
                    "v2",
                    variable("v2", "typography/body", "FLOAT", &["FONT_SIZE"], "col-1",
                        vec![("mode-1", json!(16.0))]),
                ),
            ],
        );

        let transformer = FigmaTransformer::new(&resp)
            .with_type_mappings(vec![
                ("GAP".to_string(), "spacing".to_string()),
            ]);
        let registry = transformer.transform().unwrap();

        // Only GAP variable should be emitted; FONT_SIZE variable skipped
        assert_eq!(registry.tokens.len(), 1);
        assert_eq!(registry.tokens[0].path, "spacing.sm");
        assert!(matches!(registry.tokens[0].token_type, TokenType::Dimension));
    }

    #[test]
    fn type_mappings_multiple_scopes_in_one_collection() {
        let mut col = collection("col-1", "mode-1", &[("mode-1", "Default")]);
        col.name = "Typography".to_string();
        let resp = response(
            vec![("col-1", col)],
            vec![
                (
                    "v1",
                    variable("v1", "type/body/font-size", "FLOAT", &["FONT_SIZE"], "col-1",
                        vec![("mode-1", json!(16.0))]),
                ),
                (
                    "v2",
                    variable("v2", "type/body/line-height", "FLOAT", &["LINE_HEIGHT"], "col-1",
                        vec![("mode-1", json!(24.0))]),
                ),
                (
                    "v3",
                    variable("v3", "type/body/font-family", "STRING", &["FONT_FAMILY"], "col-1",
                        vec![("mode-1", json!("Inter"))]),
                ),
            ],
        );

        let transformer = FigmaTransformer::new(&resp)
            .with_type_mappings(vec![
                ("FONT_SIZE".to_string(), "fontSize".to_string()),
                ("LINE_HEIGHT".to_string(), "dimension".to_string()),
                // FONT_FAMILY not in mappings → skipped
            ]);
        let registry = transformer.transform().unwrap();

        assert_eq!(registry.tokens.len(), 2);
        let paths: Vec<&str> = registry.tokens.iter().map(|t| t.path.as_str()).collect();
        assert!(paths.contains(&"type.body.font-size"));
        assert!(paths.contains(&"type.body.line-height"));
    }

    #[test]
    fn breakpoint_extraction_ordered_ascending() {
        let mut bp_col = collection("bp-col", "mode-1", &[("mode-1", "Default")]);
        bp_col.name = "Breakpoints".to_string();
        let resp = response(
            vec![("bp-col", bp_col)],
            vec![
                ("bp1", variable("bp1", "breakpoint/VPL", "FLOAT", &["GAP"], "bp-col",
                    vec![("mode-1", json!(1024.0))])),
                ("bp2", variable("bp2", "breakpoint/VPS", "FLOAT", &["GAP"], "bp-col",
                    vec![("mode-1", json!(576.0))])),
                ("bp3", variable("bp3", "breakpoint/VPM", "FLOAT", &["GAP"], "bp-col",
                    vec![("mode-1", json!(768.0))])),
            ],
        );

        let transformer = FigmaTransformer::new(&resp)
            .with_breakpoints_from(Some("Breakpoints".to_string()));
        let breakpoints = transformer.extract_breakpoints();

        // Must be sorted ascending by px value
        assert_eq!(breakpoints.len(), 3);
        assert_eq!(breakpoints[0], ("vps".to_string(), 576.0));
        assert_eq!(breakpoints[1], ("vpm".to_string(), 768.0));
        assert_eq!(breakpoints[2], ("vpl".to_string(), 1024.0));
    }

    #[test]
    fn breakpoint_extraction_returns_empty_when_not_configured() {
        let resp = response(vec![], vec![]);
        let transformer = FigmaTransformer::new(&resp);
        assert!(transformer.extract_breakpoints().is_empty());
    }

    #[test]
    fn breakpoint_extraction_fuzzy_collection_name() {
        let mut bp_col = collection("bp-col", "mode-1", &[("mode-1", "Default")]);
        bp_col.name = "Design Breakpoints".to_string();
        let resp = response(
            vec![("bp-col", bp_col)],
            vec![
                ("bp1", variable("bp1", "bp/SM", "FLOAT", &["GAP"], "bp-col",
                    vec![("mode-1", json!(640.0))])),
            ],
        );

        // Fuzzy match: "design breakpoints" → "designbreakpoints"
        let transformer = FigmaTransformer::new(&resp)
            .with_breakpoints_from(Some("design breakpoints".to_string()));
        let breakpoints = transformer.extract_breakpoints();

        assert_eq!(breakpoints.len(), 1);
        assert_eq!(breakpoints[0].1, 640.0);
    }

    #[test]
    fn singular_collection_config_field_works() {
        // Verify that singular `collection` field is merged into `collections`
        // at the config layer — this is tested at the config layer; here we
        // confirm the transformer correctly restricts to the named collection.
        let mut col_a = collection("col-a", "m1", &[("m1", "Default")]);
        col_a.name = "Spacing".to_string();
        let mut col_b = collection("col-b", "m1", &[("m1", "Default")]);
        col_b.name = "Typography".to_string();

        let resp = response(
            vec![("col-a", col_a), ("col-b", col_b)],
            vec![
                ("v1", variable("v1", "spacing/sm", "FLOAT", &["GAP"], "col-a",
                    vec![("m1", json!(8.0))])),
                ("v2", variable("v2", "type/body", "FLOAT", &["FONT_SIZE"], "col-b",
                    vec![("m1", json!(16.0))])),
            ],
        );

        // Only allow "Spacing" collection
        let transformer = FigmaTransformer::with_options(
            &resp,
            &HashMap::new(),
            &["Spacing".to_string()],
            &[],
        );
        let registry = transformer.transform().unwrap();
        assert_eq!(registry.tokens.len(), 1);
        assert_eq!(registry.tokens[0].path, "spacing.sm");
    }

    // ─── Phase 9.3: responsive fan-out tests ─────────────────────────────────

    #[test]
    fn responsive_multi_mode_collection_fans_out_one_token_per_mode() {
        // Typography collection with 3 modes representing breakpoints:
        // VPS (mobile-base), VPM (tablet), VPL (desktop).
        let mut typo_col = collection(
            "typo-col",
            "mode-vps",
            &[
                ("mode-vps", "VPS"),
                ("mode-vpm", "VPM"),
                ("mode-vpl", "VPL"),
            ],
        );
        typo_col.name = "Typography".to_string();

        let resp = response(
            vec![("typo-col", typo_col)],
            vec![(
                "v1",
                variable(
                    "v1",
                    "type/body/font-size",
                    "FLOAT",
                    &["FONT_SIZE"],
                    "typo-col",
                    vec![
                        ("mode-vps", json!(14.0)),
                        ("mode-vpm", json!(16.0)),
                        ("mode-vpl", json!(18.0)),
                    ],
                ),
            )],
        );

        let transformer = FigmaTransformer::new(&resp)
            .with_type_mappings(vec![("FONT_SIZE".to_string(), "fontSize".to_string())])
            .with_breakpoints_from(Some("Typography".to_string())); // same coll for simplicity

        let registry = transformer.transform().unwrap();

        // One token per mode = 3 tokens total
        assert_eq!(registry.tokens.len(), 3);

        // All have the same path (one token path, multiple scopes)
        assert!(registry.tokens.iter().all(|t| t.path == "type.body.font-size"));

        // Each carries a viewport scope
        let scopes: Vec<Option<&str>> = registry.tokens.iter()
            .map(|t| t.scope.as_deref())
            .collect();
        assert!(scopes.contains(&Some("vps")));
        assert!(scopes.contains(&Some("vpm")));
        assert!(scopes.contains(&Some("vpl")));

        // Values differ per breakpoint
        let value_for = |scope: &str| {
            registry.tokens.iter()
                .find(|t| t.scope.as_deref() == Some(scope))
                .and_then(|t| match &t.value {
                    TokenValue::Dimension(d) => Some(d.value),
                    _ => None,
                })
        };
        assert_eq!(value_for("vps"), Some(14.0));
        assert_eq!(value_for("vpm"), Some(16.0));
        assert_eq!(value_for("vpl"), Some(18.0));
    }

    #[test]
    fn responsive_mode_map_normalizes_mode_names_to_canonical_breakpoints() {
        // Raw Figma mode names like "Mobile base", "Tablet", "Desktop"
        // mapped to canonical labels via mode_map.
        let mut col = collection(
            "col-1",
            "m1",
            &[("m1", "Mobile base"), ("m2", "Tablet"), ("m3", "Desktop")],
        );
        col.name = "Spacing".to_string();

        let resp = response(
            vec![("col-1", col)],
            vec![(
                "v1",
                variable(
                    "v1", "space/gap", "FLOAT", &["GAP"], "col-1",
                    vec![("m1", json!(8.0)), ("m2", json!(12.0)), ("m3", json!(16.0))],
                ),
            )],
        );

        let mode_map: HashMap<String, String> = [
            ("Mobile base".to_string(), "vps".to_string()),
            ("Tablet".to_string(), "vpm".to_string()),
            ("Desktop".to_string(), "vpl".to_string()),
        ]
        .into_iter()
        .collect();

        let transformer = FigmaTransformer::with_options(
            &resp,
            &mode_map,
            &[],
            &[],
        )
        .with_type_mappings(vec![("GAP".to_string(), "spacing".to_string())])
        .with_breakpoints_from(Some("Spacing".to_string()));

        let registry = transformer.transform().unwrap();

        assert_eq!(registry.tokens.len(), 3);

        let scopes: std::collections::HashSet<&str> = registry.tokens.iter()
            .filter_map(|t| t.scope.as_deref())
            .collect();
        assert!(scopes.contains("vps"));
        assert!(scopes.contains("vpm"));
        assert!(scopes.contains("vpl"));
    }

    #[test]
    fn responsive_single_mode_collection_produces_static_token() {
        // A collection with only 1 mode is not responsive — scope stays None.
        let mut col = collection("col-1", "m1", &[("m1", "Default")]);
        col.name = "Spacing".to_string();

        let resp = response(
            vec![("col-1", col)],
            vec![(
                "v1",
                variable(
                    "v1", "space/gap", "FLOAT", &["GAP"], "col-1",
                    vec![("m1", json!(8.0))],
                ),
            )],
        );

        let transformer = FigmaTransformer::new(&resp)
            .with_type_mappings(vec![("GAP".to_string(), "spacing".to_string())])
            .with_breakpoints_from(Some("Spacing".to_string()));

        let registry = transformer.transform().unwrap();

        // Single token, no scope
        assert_eq!(registry.tokens.len(), 1);
        assert_eq!(registry.tokens[0].scope, None);
    }

    #[test]
    fn without_breakpoints_from_all_tokens_are_static() {
        // When breakpoints_from is NOT set, all tokens are static (scope=None),
        // preserving Phase 1–6 behaviour even for multi-mode collections.
        let mut col = collection(
            "col-1", "m1",
            &[("m1", "Light"), ("m2", "Dark")],
        );
        col.name = "Colors".to_string();

        let resp = response(
            vec![("col-1", col)],
            vec![(
                "v1",
                variable(
                    "v1", "color/primary", "COLOR", &[], "col-1",
                    vec![
                        ("m1", json!({"r": 1.0, "g": 0.0, "b": 0.0, "a": 1.0})),
                        ("m2", json!({"r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0})),
                    ],
                ),
            )],
        );

        // No breakpoints_from → Phase 1–6 mode handling (single registry, default mode)
        let transformer = FigmaTransformer::new(&resp);
        let registry = transformer.transform().unwrap();

        // 1 token, static (no scope)
        assert_eq!(registry.tokens.len(), 1);
        assert_eq!(registry.tokens[0].scope, None);
    }

    #[test]
    fn responsive_tokens_sorted_by_path_then_scope() {
        // Multi-variable responsive domain: tokens sorted path-first, scope-second.
        let mut col = collection(
            "col-1", "m1",
            &[("m1", "VPS"), ("m2", "VPM")],
        );
        col.name = "Spacing".to_string();

        let resp = response(
            vec![("col-1", col)],
            vec![
                (
                    "v2",
                    variable("v2", "space/xl", "FLOAT", &["GAP"], "col-1",
                        vec![("m1", json!(24.0)), ("m2", json!(32.0))]),
                ),
                (
                    "v1",
                    variable("v1", "space/sm", "FLOAT", &["GAP"], "col-1",
                        vec![("m1", json!(8.0)), ("m2", json!(12.0))]),
                ),
            ],
        );

        let transformer = FigmaTransformer::new(&resp)
            .with_type_mappings(vec![("GAP".to_string(), "spacing".to_string())])
            .with_breakpoints_from(Some("Spacing".to_string()));

        let registry = transformer.transform().unwrap();
        assert_eq!(registry.tokens.len(), 4);

        // path ordering: space.sm before space.xl
        assert_eq!(registry.tokens[0].path, "space.sm");
        assert_eq!(registry.tokens[1].path, "space.sm");
        assert_eq!(registry.tokens[2].path, "space.xl");
        assert_eq!(registry.tokens[3].path, "space.xl");
    }
}

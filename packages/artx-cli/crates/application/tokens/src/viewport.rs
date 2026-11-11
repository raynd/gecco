//! Viewport / responsive-context subsystem.
//!
//! Breakpoint precedence, scope normalization and render-context planning.

use std::collections::HashMap;

use anyhow::{bail, Context, Result};

use crate::build::{BuildDomain, BuildSettings};
use crate::ports::BreakpointLoader;
use crate::report::{BuildEvent, BuildReporter};
use artx_domain_tokens::ast::{project_registry_tokens, RenderScope, TokenRegistry, TokenValue};

#[derive(Debug, Clone)]
pub struct Viewport {
    /// First name is canonical; remaining names identify the same stop.
    pub names: Vec<String>,
    pub min_width: Option<String>,
}

/// Validated, ordered responsive axis. Stop zero is the base.
#[derive(Debug, Clone, Default)]
pub struct ViewportScale {
    stops: Vec<Viewport>,
}

impl ViewportScale {
    pub fn new(stops: Vec<Viewport>) -> Result<Self> {
        let mut seen = HashMap::new();
        for (index, stop) in stops.iter().enumerate() {
            if stop.names.is_empty() {
                bail!(
                    "settings.viewports[{}]: every stop needs at least one name",
                    index
                );
            }
            for name in &stop.names {
                if let Some(other) = seen.insert(name.clone(), index) {
                    bail!(
                        "settings.viewports: name '{}' is claimed by both stop {} and stop {} — a name must map to exactly one stop",
                        name, other, index
                    );
                }
            }
        }
        Ok(Self { stops })
    }

    pub fn resolve(&self, name: &str) -> Option<usize> {
        self.stops
            .iter()
            .position(|stop| stop.names.iter().any(|candidate| candidate == name))
    }

    pub fn len(&self) -> usize {
        self.stops.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stops.is_empty()
    }

    pub fn canonical(&self, index: usize) -> &str {
        &self.stops[index].names[0]
    }

    pub fn labels(&self) -> Vec<String> {
        self.stops
            .iter()
            .map(|stop| stop.names[0].clone())
            .collect()
    }
}

/// Loads breakpoint tokens for a domain. Precedence:
/// 1. **In-build contract** — a project that declares a `breakpoints` domain
///    sources the contract from that domain's registry, ingested in the same
///    build by the orchestrator and passed here as `contract`. One source of
///    truth (the domain's source, e.g. the Figma API), no file pointer, no
///    build-order dependency.
/// 2. **Project-wide** `settings.breakpoints` — a breakpoints token file
///    shared by every domain. A *missing* file is a warning, not an error
///    (axis `min_width` literals, if declared, fill the gaps); a
///    present-but-invalid file still fails the build.
/// 3. Per-domain `source.breakpoints` file — hand-authored sets (like the
///    storybook-dtcg parity reference) pin their own breakpoints file; a
///    missing pinned file is a hard error.
/// 4. Domain `generate.breakpoints` — a static preset for scale-based
///    generation only (a separate concern, never the responsive axis).
///
/// The result is a `viewport-name → pixel threshold` map (e.g.
/// `vpxs → 0px`, `vps → 576px`) consumed by [`project_viewport_order`] and
/// the renderers' media queries. When the project declares a viewport axis
/// (`settings.viewports`), the map is funneled through [`apply_axis`] before
/// being returned, so every consumer sees the axis's canonical labels.
pub fn load_breakpoints(
    settings: &BuildSettings,
    domain: &BuildDomain<'_>,
    contract: Option<&HashMap<String, String>>,
    reporter: &mut dyn BuildReporter,
) -> Result<HashMap<String, String>> {
    let mut map = HashMap::new();

    if let Some(contract) = contract {
        map = contract.clone();
    } else if let Some(source) = &settings.breakpoints {
        if let Some(loaded) = read_breakpoints(source.as_ref())? {
            map = loaded;
        } else {
            reporter.report(BuildEvent::ProjectWarning(format!(
                "Project-wide breakpoints file '{}' not found — continuing without a breakpoint contract (axis `min_width` literals, if declared, fill the gaps)",
                source.label()
            )));
        }
    } else if let Some(source) = &domain.breakpoints {
        map = read_breakpoints(source.as_ref())?.ok_or_else(|| {
            anyhow::anyhow!(
                "Breakpoint source '{}' did not provide tokens",
                source.label()
            )
        })?;
    } else if let Some(breakpoints) = &domain.generated_breakpoints {
        map = breakpoints.clone();
    }

    apply_axis(&settings.viewports, map, reporter)
}

/// Applies the project's canonical viewport axis (if declared) to a loaded
/// breakpoints map, unifying whatever source vocabulary it carries.
///
/// - Every key is resolved to the stop that claims it and renamed to that
///   stop's canonical label (its first listed name), so downstream consumers
///   — the `@media` emission, the resolver cascade, the DTCG materializer —
///   all see one vocabulary. Keys no stop claims are dropped with a warning.
/// - Where two source names claim one stop, the stop's canonical name wins
///   over its aliases; among aliases the alphabetically first wins
///   (deterministic under sorted iteration).
/// - A stop ≥ 1 that ends up with no surviving value is filled from its
///   `min_width` literal; a non-length literal there is a hard error — it is
///   the one place a hand-typed threshold may reach a media query, so a typo
///   must not silently emit `@media (min-width: …garbage…)`. Source values
///   pass through unmodified (legacy behavior).
/// - Stop 0's entry, if any, is kept but inert and never filled: the base
///   never emits a media query (renderers only query stops ≥ 1), so its
///   threshold merely survives as data (e.g. breakpoint tokens).
/// - An empty scale (no axis declared) returns the map unchanged — the
///   legacy contract-derived behavior is preserved byte-identically.
pub fn apply_axis(
    scale: &ViewportScale,
    map: HashMap<String, String>,
    reporter: &mut dyn BuildReporter,
) -> Result<HashMap<String, String>> {
    if scale.is_empty() {
        return Ok(map);
    }

    let mut canonical = HashMap::new();

    // Rename source names onto the axis. Sorted iteration keeps the
    // canonical-beats-alias rule deterministic.
    let mut names: Vec<&String> = map.keys().collect();
    names.sort();
    for name in names {
        let value = map.get(name).expect("key just collected").clone();
        match scale.resolve(name) {
            Some(stop) => {
                let label = scale.canonical(stop);
                // The canonical name's own value wins unconditionally; an
                // alias only fills the stop if nothing claimed it yet.
                if label == name || !canonical.contains_key(label) {
                    canonical.insert(label.to_string(), value);
                }
            }
            None => {
                reporter.report(BuildEvent::ProjectWarning(format!(
                    "breakpoints: name '{name}' is not claimed by any settings.viewports stop — dropping it (add it to a stop's `names` to keep it)"
                )));
            }
        }
    }

    // Fill gaps: a stop ≥ 1 with no surviving value takes its `min_width`
    // literal. Stop 0 is the base and never a query, so it is never filled.
    for (index, stop) in scale.stops.iter().enumerate() {
        if index == 0 {
            continue;
        }
        let label = scale.canonical(index).to_string();
        if canonical.contains_key(&label) {
            continue;
        }
        let Some(literal) = stop.min_width.as_deref() else {
            continue;
        };
        if parse_length_value(literal) == f64::MAX {
            bail!(
                "settings.viewports[{index}]: stop '{label}' has no source breakpoint value and its min_width '{literal}' is not a CSS length (expected e.g. \"576px\")"
            );
        }
        canonical.insert(label, literal.to_string());
    }

    Ok(canonical)
}

/// Canonicalizes a registry's responsive scopes onto the declared viewport
/// axis, and fails the build when a scope no stop claims.
///
/// A token's responsive scope is whatever the renderers see: an explicit
/// `scope` (set by the DTCG resolver or the Figma transform) or, failing
/// that, the viewport segment embedded in its path. Every such scope must
/// resolve to a stop; the token's `scope` field is then pinned to the stop's
/// canonical label so media queries, static suffixes, and manifests all use
/// the axis vocabulary. The path itself is never rewritten — path-based
/// references must keep resolving — and an explicit scope outranks the path
/// in projection, so pinning the field is sufficient.
///
/// Callers must only invoke this when an axis is declared; with an empty
/// scale it is a no-op, preserving the legacy pass-through.
pub fn normalize_scopes(
    registry: &mut TokenRegistry,
    scale: &ViewportScale,
    domain_label: &str,
) -> Result<()> {
    if scale.is_empty() {
        return Ok(());
    }

    // Project once and zip: the projection is the single source of truth for
    // what scope a token carries (explicit field, else path segment).
    let projected = project_registry_tokens(registry);
    for (token, rendered) in registry.tokens.iter_mut().zip(projected.iter()) {
        let Some(viewport) = (match &rendered.scope {
            RenderScope::Responsive { viewport } => Some(viewport.as_str()),
            RenderScope::Static => None,
        }) else {
            continue;
        };

        let Some(stop) = scale.resolve(viewport) else {
            bail!(
                "Domain '{domain_label}': token '{}' carries responsive scope '{viewport}', which no settings.viewports stop claims — add '{viewport}' to a stop's `names`",
                token.path
            );
        };

        let label = scale.canonical(stop);
        if label != viewport {
            token.scope = Some(label.to_string());
        }
    }

    Ok(())
}

fn read_breakpoints(source: &dyn BreakpointLoader) -> Result<Option<HashMap<String, String>>> {
    let Some(mut resolved) = source.load()? else {
        return Ok(None);
    };
    resolved
        .resolve_aliases()
        .context("Failed to resolve breakpoint tokens")?;
    resolved
        .evaluate_expressions()
        .context("Failed to evaluate breakpoint token expressions")?;

    Ok(Some(breakpoints_from_registry(&resolved)))
}

/// Builds a `name → threshold` map from a resolved registry's
/// `breakpoint.<name>` tokens (dimension, string, or number values).
///
/// Shared by the file-based contract readers and the in-build contract (a
/// `breakpoints` domain's own registry) so the whole contract machinery has
/// one name-derivation rule.
pub fn breakpoints_from_registry(registry: &TokenRegistry) -> HashMap<String, String> {
    registry
        .tokens
        .iter()
        .filter_map(|token| {
            let name = token.path.strip_prefix("breakpoint.")?;
            let value = match &token.value {
                TokenValue::Dimension(d) => format!("{}{}", d.value, d.unit),
                TokenValue::String(s) => s.clone(),
                TokenValue::Number(n) => n.to_string(),
                _ => return None,
            };
            Some((name.to_string(), value))
        })
        .collect()
}

/// Resolves a project-wide viewport order from the breakpoints definition.
///
/// The breakpoint file is the single source of truth for responsive axes, so
/// this orders its keys by ascending pixel length. This intentionally does
/// **not** fall back to a domain's own tokens: when multiple domains each
/// define viewports that differ (e.g. Figma declares `vpxs/vps/…` while the
/// design system uses `xs/md/lg`), every domain must resolve against this one
/// order so responsive output is consistent across the whole build.
pub fn project_viewport_order(breakpoints: &HashMap<String, String>) -> Vec<String> {
    let mut pairs: Vec<(String, f64)> = breakpoints
        .iter()
        .map(|(name, value)| (name.clone(), parse_length_value(value)))
        .collect();
    pairs.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    pairs.into_iter().map(|(name, _)| name).collect()
}

/// Maps configured viewport aliases onto the resolved viewport order.
pub fn resolve_viewport_aliases(
    configured: &HashMap<String, String>,
    ordered: &[String],
) -> HashMap<String, String> {
    ordered
        .iter()
        .filter_map(|vp| configured.get(vp).map(|alias| (vp.clone(), alias.clone())))
        .collect()
}

/// Parses a CSS length (`px`/`rem`/`em`/bare number) into an `f64` for sorting.
///
/// Unparseable values fall back to `f64::MAX` so they sort last.
fn parse_length_value(value: &str) -> f64 {
    let trimmed = value.trim();
    if let Some(px) = trimmed.strip_suffix("px") {
        return px.trim().parse::<f64>().unwrap_or(f64::MAX);
    }
    if let Some(rem) = trimmed.strip_suffix("rem") {
        return rem
            .trim()
            .parse::<f64>()
            .map(|v| v * 16.0)
            .unwrap_or(f64::MAX);
    }
    if let Some(em) = trimmed.strip_suffix("em") {
        return em
            .trim()
            .parse::<f64>()
            .map(|v| v * 16.0)
            .unwrap_or(f64::MAX);
    }
    trimmed.parse::<f64>().unwrap_or(f64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use artx_domain_tokens::ast::ResolvedToken;

    #[test]
    fn breakpoints_from_registry_maps_breakpoint_tokens_only() {
        let mut registry = TokenRegistry::new();
        registry.tokens.push(dim_token("breakpoint.vpxs", None));
        registry.tokens.push(dim_token("breakpoint.vpsm", None));
        registry.tokens.push(dim_token("spacing.gap", None));

        let map = breakpoints_from_registry(&registry);

        assert_eq!(map.get("vpxs").map(String::as_str), Some("1rem"));
        assert_eq!(map.get("vpsm").map(String::as_str), Some("1rem"));
        assert!(!map.contains_key("spacing.gap"));
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn parse_length_value_handles_px_rem_em_and_unparseable() {
        assert_eq!(parse_length_value("16px"), 16.0);
        assert_eq!(parse_length_value("2rem"), 32.0);
        assert_eq!(parse_length_value("1em"), 16.0);
        assert_eq!(parse_length_value("48"), 48.0);

        // Unparseable values fall back to f64::MAX and sort last.
        assert_eq!(parse_length_value("nope"), f64::MAX);
        assert_eq!(parse_length_value(""), f64::MAX);
    }

    #[test]
    fn resolve_viewport_aliases_maps_only_configured() {
        let mut configured = HashMap::new();
        configured.insert("sm".to_string(), "vps".to_string());
        configured.insert("lg".to_string(), "vpl".to_string());

        let ordered = vec!["sm".to_string(), "md".to_string(), "lg".to_string()];
        let aliases = resolve_viewport_aliases(&configured, &ordered);

        assert_eq!(aliases.get("sm").map(String::as_str), Some("vps"));
        assert_eq!(aliases.get("lg").map(String::as_str), Some("vpl"));
        assert!(!aliases.contains_key("md"));
    }

    fn scale(stops: &[(&[&str], Option<&str>)]) -> ViewportScale {
        ViewportScale::new(
            stops
                .iter()
                .map(|(names, min_width)| Viewport {
                    names: names.iter().map(|s| s.to_string()).collect(),
                    min_width: min_width.map(|s| s.to_string()),
                })
                .collect(),
        )
        .unwrap()
    }

    #[test]
    fn apply_axis_no_axis_leaves_map_unchanged() {
        let mut map = HashMap::new();
        map.insert("sm".to_string(), "576px".to_string());
        map.insert("weird".to_string(), "1px".to_string());

        let result =
            apply_axis(&ViewportScale::default(), map, &mut |_: BuildEvent<'_>| {}).unwrap();

        assert_eq!(result.get("sm").map(String::as_str), Some("576px"));
        assert_eq!(result.get("weird").map(String::as_str), Some("1px"));
    }

    #[test]
    fn apply_axis_renames_to_canonical_and_drops_unclaimed() {
        let scale = scale(&[
            (&["vps"], None),
            (&["vpxs", "xs"], Some("375px")),
            (&["vpm", "md"], Some("768px")),
        ]);
        let mut map = HashMap::new();
        map.insert("xs".to_string(), "375px".to_string());
        map.insert("md".to_string(), "768px".to_string());
        map.insert("vps".to_string(), "0px".to_string());
        map.insert("bogus".to_string(), "1px".to_string());

        let mut warnings = Vec::new();
        let result = apply_axis(&scale, map, &mut |event: BuildEvent<'_>| {
            if let BuildEvent::ProjectWarning(message) = event {
                warnings.push(message);
            }
        })
        .unwrap();
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("'bogus'"));

        assert_eq!(
            result.len(),
            3,
            "unclaimed 'bogus' must be dropped: {result:?}"
        );
        assert_eq!(result.get("vps").map(String::as_str), Some("0px"));
        assert_eq!(result.get("vpxs").map(String::as_str), Some("375px"));
        assert_eq!(result.get("vpm").map(String::as_str), Some("768px"));
        assert!(!result.contains_key("xs"));
        assert!(!result.contains_key("md"));
        assert!(!result.contains_key("bogus"));
    }

    #[test]
    fn apply_axis_fills_stops_from_min_width_and_keeps_stop_zero_inert() {
        let scale = scale(&[
            (&["vps"], Some("5px")), // stop 0 — a literal must NOT be filled in
            (&["vpxs"], Some("375px")),
            (&["vpm"], None), // no literal, no source value → absent, not an error
        ]);
        let mut map = HashMap::new();
        map.insert("vps".to_string(), "0px".to_string());

        let result = apply_axis(&scale, map, &mut |_: BuildEvent<'_>| {}).unwrap();

        assert_eq!(
            result.get("vps").map(String::as_str),
            Some("0px"),
            "stop 0 keeps its source value"
        );
        assert_eq!(
            result.get("vpxs").map(String::as_str),
            Some("375px"),
            "stop ≥ 1 filled from literal"
        );
        assert!(
            !result.contains_key("vpm"),
            "gap without a literal stays absent (the caller warns)"
        );
    }

    #[test]
    fn apply_axis_prefers_canonical_value_over_alias() {
        let scale = scale(&[(&["vpxs", "xs"], None)]);
        let mut map = HashMap::new();
        map.insert("xs".to_string(), "375px".to_string());
        map.insert("vpxs".to_string(), "500px".to_string());

        let result = apply_axis(&scale, map, &mut |_: BuildEvent<'_>| {}).unwrap();

        assert_eq!(result.get("vpxs").map(String::as_str), Some("500px"));
    }

    #[test]
    fn apply_axis_rejects_non_length_min_width_literal() {
        let scale = scale(&[(&["vps"], None), (&["vpxs"], Some("weird"))]);
        let mut map = HashMap::new();
        map.insert("vps".to_string(), "0px".to_string());

        let err = apply_axis(&scale, map, &mut |_: BuildEvent<'_>| {})
            .unwrap_err()
            .to_string();
        assert!(err.contains("min_width"), "{err}");
        assert!(err.contains("weird"), "{err}");
    }

    fn dim_token(path: &str, scope: Option<&str>) -> ResolvedToken {
        use artx_domain_tokens::ast::{DimensionValue, TokenType};
        ResolvedToken {
            path: path.to_string(),
            name: path.rsplit('.').next().unwrap_or(path).to_string(),
            token_type: TokenType::Dimension,
            value: TokenValue::Dimension(DimensionValue {
                value: 1.0,
                unit: "rem".to_string(),
            }),
            scope: scope.map(|s| s.to_string()),
            description: None,
        }
    }

    #[test]
    fn normalize_scopes_renames_to_canonical_label() {
        let scale = scale(&[(&["vpxs"], None), (&["vps", "sm"], None)]);
        let mut registry = TokenRegistry::new();
        registry
            .tokens
            .push(dim_token("typography.h1.size", Some("sm")));

        normalize_scopes(&mut registry, &scale, "typography").unwrap();

        assert_eq!(
            registry.tokens[0].scope.as_deref(),
            Some("vps"),
            "scope must be pinned to the stop's canonical label"
        );
        assert_eq!(
            registry.tokens[0].path, "typography.h1.size",
            "the path must never be rewritten"
        );
    }

    #[test]
    fn normalize_scopes_renames_path_embedded_viewports() {
        // A token whose viewport lives in its path (the scale generator's
        // shape: group.name.viewport.property) carries an effective scope the
        // renderers see even with `scope = None` — the axis must canonicalize
        // that too, by pinning the field (which outranks the path).
        let scale = scale(&[(&["vpxs"], None), (&["vps", "sm"], None)]);
        let mut registry = TokenRegistry::new();
        registry
            .tokens
            .push(dim_token("font.h1.sm.font-size", None));

        normalize_scopes(&mut registry, &scale, "typography").unwrap();

        assert_eq!(registry.tokens[0].scope.as_deref(), Some("vps"));
        assert_eq!(registry.tokens[0].path, "font.h1.sm.font-size");
    }

    #[test]
    fn normalize_scopes_fails_on_unclaimed_scope() {
        let scale = scale(&[(&["vpxs"], None), (&["vps"], None)]);
        let mut registry = TokenRegistry::new();
        registry
            .tokens
            .push(dim_token("typography.h1.size", Some("md")));

        let err = normalize_scopes(&mut registry, &scale, "typography")
            .unwrap_err()
            .to_string();
        assert!(err.contains("typography"), "names the domain: {err}");
        assert!(
            err.contains("typography.h1.size"),
            "names the token path: {err}"
        );
        assert!(err.contains("md"), "names the offending scope: {err}");
        assert!(
            err.contains("settings.viewports"),
            "points at the fix: {err}"
        );
    }

    #[test]
    fn normalize_scopes_is_a_noop_without_an_axis() {
        let mut registry = TokenRegistry::new();
        registry
            .tokens
            .push(dim_token("typography.h1.size", Some("anything")));

        normalize_scopes(&mut registry, &ViewportScale::default(), "typography").unwrap();

        assert_eq!(registry.tokens[0].scope.as_deref(), Some("anything"));
    }
}

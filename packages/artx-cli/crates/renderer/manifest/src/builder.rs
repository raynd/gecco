//! Manifest builder — assembles a [`Manifest`] from artx pipeline output.
//!
//! Receives the source-agnostic `ProcessedTokens` and `RenderContext` from
//! artx-core. Has no knowledge of the original token source format (DTCG,
//! generator preset, future Figma adapter, etc.).
//!
//! # Data flow
//!
//! ```text
//! ProcessedTokens.registry  ─┐
//! ProcessedTokens.metadata  ─┤── build_manifest() ──► Manifest
//! RenderContext              ─┘
//! ```

use std::collections::BTreeMap;

use artx_core::domain::handler::ProcessedTokens;
use artx_core::domain::naming::{NamingContext, TokenNaming};
use artx_core::model::{RenderScope, RenderToken, project_registry_tokens};
use artx_core::ports::renderer::RenderContext;

use crate::schema::{
    Manifest, ManifestGroup, ManifestProperty, ManifestToken, ManifestValue, ManifestViewport,
};
use crate::wcag::wcag_for_hex;

const SCHEMA_URI: &str = "https://artx.dev/schemas/manifest/v1.json";
const MANIFEST_VERSION: &str = "1";

/// Assemble a [`Manifest`] from processed tokens and render context.
///
/// Called by [`ManifestRenderer::render`]. Pure function — no I/O.
pub fn build_manifest(
    tokens: &ProcessedTokens,
    naming: &TokenNaming,
    context: &RenderContext,
    artx_version: &str,
    generated_at: &str,
) -> Manifest {
    let projected = project_registry_tokens(&tokens.registry);

    let viewports = build_viewports(context);
    let scale = build_scale(tokens);
    let groups = build_groups(&projected, tokens, naming, context);

    Manifest {
        schema: SCHEMA_URI.to_string(),
        version: MANIFEST_VERSION.to_string(),
        generated_at: generated_at.to_string(),
        artx_version: artx_version.to_string(),
        domain: tokens.domain.clone(),
        prefix: context.prefix.clone(),
        subject: context.subject.clone(),
        scale,
        viewports,
        groups,
    }
}

/// Build ordered viewport definitions from render context.
fn build_viewports(context: &RenderContext) -> Vec<ManifestViewport> {
    context
        .viewports
        .iter()
        .map(|internal| ManifestViewport {
            name: context.output_viewport(internal).to_string(),
            min_width: context
                .breakpoints
                .get(internal)
                .cloned()
                .unwrap_or_else(|| "0px".to_string()),
        })
        .collect()
}

/// Extract scale metadata from ProcessedTokens.metadata if present.
fn build_scale(
    tokens: &ProcessedTokens,
) -> Option<crate::schema::ManifestScale> {
    let ratio_str = tokens.metadata.get("scale_ratio")?;
    let ratio: f64 = ratio_str.parse().ok()?;

    let name = tokens
        .metadata
        .get("scale_name")
        .cloned()
        .unwrap_or_else(|| "custom".to_string());

    let base = tokens
        .metadata
        .get("scale_base")
        .cloned()
        .unwrap_or_else(|| "1rem".to_string());

    let base_unit = if base.ends_with("rem") {
        "rem"
    } else if base.ends_with("px") {
        "px"
    } else {
        "rem"
    }
    .to_string();

    Some(crate::schema::ManifestScale {
        name,
        ratio,
        base,
        base_unit,
    })
}

/// Group flat `RenderToken`s by `group` field, then by `name`, building
/// `ManifestGroup` → `ManifestToken` → `ManifestProperty` → `ManifestValue`.
fn build_groups(
    projected: &[RenderToken],
    tokens: &ProcessedTokens,
    naming: &TokenNaming,
    context: &RenderContext,
) -> Vec<ManifestGroup> {
    // Collect groups in first-seen order.
    let mut group_order: Vec<String> = Vec::new();
    // group → token_name → property → viewport → value
    let mut tree: BTreeMap<String, BTreeMap<String, BTreeMap<String, BTreeMap<String, String>>>> =
        BTreeMap::new();
    // token descriptions from registry
    let mut descriptions: BTreeMap<String, Option<String>> = BTreeMap::new();

    for token in projected {
        let group = if token.group.is_empty() {
            context.subject.clone()
        } else {
            token.group.clone()
        };
        let viewport = match &token.scope {
            RenderScope::Static => "static".to_string(),
            RenderScope::Responsive { viewport } => context.output_viewport(viewport).to_string(),
        };

        if !group_order.contains(&group) {
            group_order.push(group.clone());
        }

        tree.entry(group.clone())
            .or_default()
            .entry(token.name.clone())
            .or_default()
            .entry(token.property.clone())
            .or_default()
            .insert(viewport, token.value.clone());

        // Store description if not yet set
        let key = format!("{}.{}", group, token.name);
        descriptions.entry(key.clone()).or_insert_with(|| {
            // Try to find description in original registry
            tokens
                .registry
                .tokens
                .iter()
                .find(|t| t.path.starts_with(&key) || t.path.contains(&token.name))
                .and_then(|t| t.description.clone())
        });
    }

    group_order
        .iter()
        .filter_map(|group_name| {
            let token_map = tree.get(group_name)?;
            let mut token_order: Vec<&String> = token_map.keys().collect();
            // Keep insertion order — BTreeMap is alphabetical but that's fine for stability.
            token_order.sort();

            let manifest_tokens: Vec<ManifestToken> = token_order
                .iter()
                .map(|token_name| {
                    let prop_map = &token_map[*token_name];
                    let desc_key = format!("{}.{}", group_name, token_name);
                    let description = descriptions.get(&desc_key).cloned().flatten();

                    let css_var = build_working_css_var(
                        naming,
                        &context.prefix,
                        &context.subject,
                        group_name,
                        token_name,
                        prop_map.keys().next().map(String::as_str).unwrap_or(""),
                    );

                    let properties = build_properties(prop_map, naming, context, group_name, token_name);

                    // WCAG: for color tokens, compute from the first static/static value
                    let wcag = build_wcag(prop_map);

                    ManifestToken {
                        name: (*token_name).clone(),
                        description,
                        step: None, // Scale step extraction is future work
                        css_var: Some(css_var),
                        properties,
                        wcag,
                    }
                })
                .collect();

            Some(ManifestGroup {
                name: group_name.clone(),
                tokens: manifest_tokens,
            })
        })
        .collect()
}

/// Build `ManifestProperty` entries for a single token.
fn build_properties(
    prop_map: &BTreeMap<String, BTreeMap<String, String>>,
    naming: &TokenNaming,
    context: &RenderContext,
    group: &str,
    token_name: &str,
) -> BTreeMap<String, ManifestProperty> {
    let mut result = BTreeMap::new();

    for (prop_name, viewport_values) in prop_map {
        let css_var = if prop_name != "value" {
            Some(build_working_css_var(
                naming,
                &context.prefix,
                &context.subject,
                group,
                token_name,
                prop_name,
            ))
        } else {
            None
        };

        let values: BTreeMap<String, ManifestValue> = viewport_values
            .iter()
            .map(|(vp, val)| {
                let px = compute_px(val);
                (
                    vp.clone(),
                    ManifestValue {
                        value: val.clone(),
                        px,
                    },
                )
            })
            .collect();

        result.insert(
            prop_name.clone(),
            ManifestProperty { css_var, values },
        );
    }

    result
}

/// Build the working (responsive) CSS variable name for a token.
fn build_working_css_var(
    naming: &TokenNaming,
    prefix: &str,
    subject: &str,
    group: &str,
    name: &str,
    property: &str,
) -> String {
    let ctx = NamingContext {
        prefix,
        subject,
        group,
        name,
        property,
        viewport: "",
    };
    format!("--{}", naming.format_working(&ctx))
}

/// Attempt to compute a pixel equivalent from a value string.
///
/// Handles `rem` (assuming 16px root) and `px` values.
/// Returns `None` for unitless values, named values, or unknown units.
fn compute_px(value: &str) -> Option<String> {
    if let Some(rem_str) = value.strip_suffix("rem") {
        let rem: f64 = rem_str.trim().parse().ok()?;
        let px = rem * 16.0;
        // Format: no trailing zeros, max 2 decimal places
        let formatted = if px.fract() == 0.0 {
            format!("{}px", px as i64)
        } else {
            let s = format!("{:.2}", px);
            format!("{}px", s.trim_end_matches('0').trim_end_matches('.'))
        };
        Some(formatted)
    } else if value.ends_with("px") {
        Some(value.to_string())
    } else {
        None
    }
}

/// Attempt to compute WCAG contrast data for color tokens.
///
/// Looks for a property named "value" or any property whose value looks like
/// a hex color. Returns `None` for non-color tokens.
fn build_wcag(
    prop_map: &BTreeMap<String, BTreeMap<String, String>>,
) -> Option<crate::schema::ManifestWcag> {
    // Look for a hex color value in any property
    for viewport_values in prop_map.values() {
        for val in viewport_values.values() {
            let v = val.trim();
            if v.starts_with('#') && (v.len() == 4 || v.len() == 7) {
                return wcag_for_hex(v);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_px_rem() {
        assert_eq!(compute_px("1rem"), Some("16px".to_string()));
        assert_eq!(compute_px("1.618rem"), Some("25.89px".to_string()));
        assert_eq!(compute_px("0.5rem"), Some("8px".to_string()));
    }

    #[test]
    fn compute_px_passthrough() {
        assert_eq!(compute_px("16px"), Some("16px".to_string()));
    }

    #[test]
    fn compute_px_unitless() {
        assert_eq!(compute_px("1.5"), None);
        assert_eq!(compute_px("400"), None);
        assert_eq!(compute_px("normal"), None);
    }
}

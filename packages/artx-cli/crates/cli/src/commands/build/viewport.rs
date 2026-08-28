//! Viewport / responsive-context subsystem.
//!
//! Builds the `RenderContext` pieces a domain needs: breakpoints, the ordered
//! viewport list, and viewport → alias mappings. Pure except `load_breakpoints`,
//! which reads a breakpoints token file via the `TokenSource` port.

use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result};

use crate::config::DomainConfig;
use crate::container::Container;
use artx_domain_tokens::ast::TokenValue;

/// Loads breakpoint tokens for a domain. Precedence:
/// 1. **Project-wide** `settings.breakpoints` — the single source of truth
///    shared by every domain (the preferred contract).
/// 2. Per-domain `source.breakpoints` file — hand-authored sets (like the
///    storybook-dtcg parity reference) pin their own breakpoints file.
/// 3. Domain `generate.breakpoints` — a static preset for scale-based
///    generation only (a separate concern, never the responsive axis).
///
/// The result is a `viewport-name → pixel threshold` map (e.g.
/// `vpxs → 0px`, `vps → 576px`) consumed by [`project_viewport_order`] and
/// the renderers' media queries.
pub(crate) fn load_breakpoints(
    container: &Container,
    config: &crate::config::Config,
    domain: &DomainConfig,
) -> Result<HashMap<String, String>> {
    let source = container.get_tokens_file_source();

    // Project-wide breakpoints take precedence — the single source of truth.
    if let Some(path) = &config.settings.breakpoints {
        return read_breakpoints_file(source.as_ref(), path);
    }

    // Per-domain fallback: a domain may pin its own breakpoints file.
    if let Some(path) = &domain.source.breakpoints {
        return read_breakpoints_file(source.as_ref(), path);
    }

    // Fall back to a domain's `generate.breakpoints` (a static preset for
    // scale-based generation only), preserving the legacy behavior.
    if let Some(ref gen_config) = domain.generate {
        if let Some(ref breakpoints) = gen_config.breakpoints {
            return Ok(breakpoints.clone());
        }
    }

    Ok(HashMap::new())
}

/// Parses a DTCG breakpoints file (`breakpoint.<name>` tokens with length
/// values) into an ordered-independent `name → threshold` map.
fn read_breakpoints_file(
    source: &dyn artx_port_inbound::TokenSource,
    path: &Path,
) -> Result<HashMap<String, String>> {
    let mut resolved = artx_adapter_tokens_file::parse_file_with_source(source, path)
        .with_context(|| format!("Failed to parse breakpoints: {}", path.display()))?;
    resolved
        .resolve_aliases()
        .context("Failed to resolve breakpoint tokens")?;
    resolved
        .evaluate_expressions()
        .context("Failed to evaluate breakpoint token expressions")?;

    Ok(resolved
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
        .collect())
}

/// Resolves a project-wide viewport order from the breakpoints definition.
///
/// The breakpoint file is the single source of truth for responsive axes, so
/// this orders its keys by ascending pixel length. This intentionally does
/// **not** fall back to a domain's own tokens: when multiple domains each
/// define viewports that differ (e.g. Figma declares `vpxs/vps/…` while the
/// design system uses `xs/md/lg`), every domain must resolve against this one
/// order so responsive output is consistent across the whole build.
pub(crate) fn project_viewport_order(breakpoints: &HashMap<String, String>) -> Vec<String> {
    let mut pairs: Vec<(String, f64)> = breakpoints
        .iter()
        .map(|(name, value)| (name.clone(), parse_length_value(value)))
        .collect();
    pairs.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    pairs.into_iter().map(|(name, _)| name).collect()
}

/// Maps configured viewport aliases onto the resolved viewport order.
pub(crate) fn resolve_viewport_aliases(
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
}

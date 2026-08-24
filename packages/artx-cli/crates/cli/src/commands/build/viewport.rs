//! Viewport / responsive-context subsystem.
//!
//! Builds the `RenderContext` pieces a domain needs: breakpoints, the ordered
//! viewport list, and viewport → alias mappings. Pure except `load_breakpoints`,
//! which reads a breakpoints token file via the `TokenSource` port.

use std::collections::HashMap;

use anyhow::{Context, Result};

use crate::config::{DomainConfig, Settings};
use crate::container::Container;
use artx_domain_tokens::ast::{collect_viewports, RenderToken, TokenValue};

/// Loads breakpoint tokens for a domain, either from its `generate.breakpoints`
/// (static) or from a `source.breakpoints` token file.
pub(crate) fn load_breakpoints(
    container: &Container,
    domain: &DomainConfig,
) -> Result<HashMap<String, String>> {
    if let Some(ref gen_config) = domain.generate {
        if let Some(ref breakpoints) = gen_config.breakpoints {
            return Ok(breakpoints.clone());
        }
    }

    let Some(path) = domain.source.breakpoints.as_ref() else {
        return Ok(HashMap::new());
    };

    let source = container.get_tokens_file_source();
    let mut resolved = artx_adapter_tokens_file::parse_file_with_source(source.as_ref(), path)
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

/// Produces an ordered, de-duplicated viewport list for a domain.
///
/// Precedence: generation viewports, then `settings.viewport_order`, then
/// breakpoints sorted by their parsed length, then any viewports discovered in
/// the projected tokens.
pub(crate) fn resolve_viewport_order(
    settings: &Settings,
    domain: &DomainConfig,
    projected: &[RenderToken],
    breakpoints: &HashMap<String, String>,
) -> Vec<String> {
    let mut ordered = Vec::new();

    if let Some(gen) = &domain.generate {
        if let Some(vps) = &gen.viewports {
            ordered.extend(vps.clone());
        }
    }

    for vp in &settings.viewport_order {
        if !ordered.contains(vp) {
            ordered.push(vp.clone());
        }
    }

    if ordered.is_empty() && !breakpoints.is_empty() {
        let mut pairs: Vec<(String, f64)> = breakpoints
            .iter()
            .map(|(name, value)| (name.clone(), parse_length_value(value)))
            .collect();
        pairs.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        ordered.extend(pairs.into_iter().map(|(name, _)| name));
    }

    for vp in collect_viewports(projected) {
        if !ordered.contains(&vp) {
            ordered.push(vp);
        }
    }

    ordered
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
    use crate::config::{GenerateConfig, NamingConfig, OutputConfig, SourceConfig, SourceType};

    fn domain_with(breakpoints: HashMap<String, String>) -> DomainConfig {
        DomainConfig {
            generate: Some(GenerateConfig {
                strategy: "modular-scale".to_string(),
                scale: "golden-ratio".to_string(),
                base_value: 1.0,
                base_unit: "rem".to_string(),
                steps: Default::default(),
                font_family: None,
                viewports: None,
                responsive: None,
                breakpoints: Some(breakpoints),
            }),
            source: SourceConfig {
                source_type: SourceType::File,
                config: None,
                scales: None,
                breakpoints: None,
                overrides: vec![],
                resolver: None,
                viewport_modifier: "viewport".to_string(),
                figma: None,
            },
            output: OutputConfig {
                directory: std::path::PathBuf::from("./build"),
                filename: "x".to_string(),
                formats: vec![],
                paths: HashMap::new(),
            },
            naming: NamingConfig {
                static_pattern: None,
                working_pattern: None,
            },
            subject: "x".to_string(),
        }
    }

    fn settings(viewport_order: &[&str]) -> Settings {
        Settings {
            prefix: "ds".to_string(),
            output: Some(std::path::PathBuf::from("./build")),
            viewport_order: viewport_order.iter().map(|s| s.to_string()).collect(),
            viewport_aliases: HashMap::new(),
        }
    }

    #[test]
    fn resolve_viewport_order_prefers_generation_then_settings() {
        let domain = domain_with(HashMap::new());
        let settings = settings(&["md", "lg"]);
        let projected: Vec<RenderToken> = Vec::new();

        // generate.viewports wins, settings fills the rest, no dedup of overlaps.
        let mut domain = domain;
        domain.generate.as_mut().unwrap().viewports =
            Some(vec!["sm".to_string(), "md".to_string()]);

        let order = resolve_viewport_order(&settings, &domain, &projected, &HashMap::new());
        assert_eq!(order, vec!["sm", "md", "lg"]);
    }

    #[test]
    fn resolve_viewport_order_deduplicates() {
        let domain = domain_with(HashMap::new());
        let settings = settings(&["sm", "md", "lg"]);
        let projected: Vec<RenderToken> = Vec::new();

        // generate viewports duplicate a settings entry; dedup keeps first order.
        let mut domain = domain;
        domain.generate.as_mut().unwrap().viewports =
            Some(vec!["sm".to_string(), "md".to_string(), "lg".to_string()]);

        let order = resolve_viewport_order(&settings, &domain, &projected, &HashMap::new());
        assert_eq!(order, vec!["sm", "md", "lg"]);
    }

    #[test]
    fn resolve_viewport_order_sorts_by_breakpoint_length_when_no_viewports() {
        let mut breakpoints = HashMap::new();
        breakpoints.insert("lg".to_string(), "1024px".to_string());
        breakpoints.insert("sm".to_string(), "375px".to_string());
        breakpoints.insert("md".to_string(), "768px".to_string());

        let domain = domain_with(breakpoints);
        let settings = settings(&[]);
        let projected: Vec<RenderToken> = Vec::new();

        // No generate/settings viewports → sort breakpoints by parsed length.
        let order = resolve_viewport_order(&settings, &domain, &projected, &breakpoints_map());
        assert_eq!(order, vec!["sm", "md", "lg"]);
    }

    fn breakpoints_map() -> HashMap<String, String> {
        let mut m = HashMap::new();
        m.insert("lg".to_string(), "1024px".to_string());
        m.insert("sm".to_string(), "375px".to_string());
        m.insert("md".to_string(), "768px".to_string());
        m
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
}

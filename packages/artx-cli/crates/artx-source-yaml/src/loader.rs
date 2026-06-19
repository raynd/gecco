//! DTCG YAML loader.
//!
//! Extracts typography data from DTCG-compliant configuration files and
//! transforms it into intermediate structures for domain processing.

use anyhow::Result;
use std::collections::HashMap;

use super::models::*;

/// Intermediate data extracted from DTCG config.
#[derive(Debug)]
pub struct LoadedData {
    /// Base font size (mobile-first, e.g., "1.5rem").
    pub base_font_size: String,

    /// Scale ratio (e.g., 1.25 for major-third).
    pub scale: f64,

    /// Typography tokens with step, responsive multipliers, and line-heights.
    pub types: Vec<TypeEntry>,

    /// Ordered viewports (smallest first).
    pub viewports: Vec<String>,

    /// Breakpoint values by viewport name.
    pub breakpoints: HashMap<String, String>,
}

/// A single typography token entry.
#[derive(Debug)]
pub struct TypeEntry {
    pub name: String,
    pub group: String,
    pub step: i32,

    /// Per-viewport responsive multipliers.
    pub responsive: HashMap<String, f64>,

    /// Per-viewport line heights.
    pub line_height: HashMap<String, f64>,
}

/// Extracts and transforms DTCG config into LoadedData.
///
/// # Arguments
///
/// * `config` - Main DTCG typography configuration
/// * `scales_config` - Scale presets (e.g., "minor-third" → 1.200)
/// * `breakpoints_config` - Breakpoint definitions
pub fn load_all(
    config: &DtcgConfig,
    scales_config: Option<&ScalesConfig>,
    breakpoints_config: Option<&BreakpointsConfig>,
) -> Result<LoadedData> {
    let extensions = config
        .typography
        .extensions
        .as_ref()
        .and_then(|e| e.ds.as_ref())
        .ok_or_else(|| anyhow::anyhow!("Missing $extensions.ds in typography group"))?;

    let base = extensions
        .base
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("Missing $extensions.ds.base"))?;
    let base_font_size = base.font_size.clone();

    let scale_name = extensions
        .scale
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("Missing $extensions.ds.scale"))?;
    let scale = resolve_scale(scale_name, scales_config)?;

    let (viewports, breakpoints) = extract_breakpoints(config, breakpoints_config)?;

    let mut types = extract_types(&config.typography.tokens)?;
    types.sort_by_key(|t| t.step);

    Ok(LoadedData {
        base_font_size,
        scale,
        types,
        viewports,
        breakpoints,
    })
}

/// Resolves a scale preset name to its numeric ratio.
///
/// Accepts either a direct numeric value (e.g., "1.25") or a preset name
/// (e.g., "major-third") that will be looked up in the scales config.
fn resolve_scale(name: &str, scales_config: Option<&ScalesConfig>) -> Result<f64> {
    if let Ok(num) = name.parse::<f64>() {
        return Ok(num);
    }

    if let Some(cfg) = scales_config {
        cfg.scale.get(name).map(|t| t.value).ok_or_else(|| {
            let available: Vec<_> = cfg.scale.keys().collect();
            anyhow::anyhow!(
                "Unknown scale preset '{}'. Available presets: {:?}",
                name,
                available
            )
        })
    } else {
        anyhow::bail!(
            "Scale preset '{}' used but no scales config file provided. \
            Either use numeric values or configure 'scales:' path in cli.config.yaml",
            name
        )
    }
}

/// Extracts breakpoints and determines viewport order dynamically.
///
/// Breakpoints are sorted by their numeric min-width value (smallest first)
/// to support mobile-first CSS output.
fn extract_breakpoints(
    config: &DtcgConfig,
    breakpoints_config: Option<&BreakpointsConfig>,
) -> Result<(Vec<String>, HashMap<String, String>)> {
    let breakpoints: HashMap<String, String> = if let Some(bp_config) = breakpoints_config {
        bp_config
            .breakpoint
            .iter()
            .map(|(k, v)| (k.clone(), v.value.to_string_value()))
            .collect()
    } else if let Some(bp_tokens) = &config.breakpoint {
        bp_tokens
            .iter()
            .map(|(k, v)| (k.clone(), v.value.to_string_value()))
            .collect()
    } else {
        anyhow::bail!(
            "No breakpoints defined — provide either inline or separate breakpoints config"
        )
    };

    let mut viewport_order: Vec<(String, u32)> = breakpoints
        .iter()
        .filter_map(|(vp, bp_value)| parse_px_value(bp_value).map(|px| (vp.clone(), px)))
        .collect();

    viewport_order.sort_by_key(|(_, px)| *px);

    let viewports: Vec<String> = viewport_order.into_iter().map(|(vp, _)| vp).collect();

    if viewports.is_empty() {
        anyhow::bail!(
            "No valid breakpoints found. Breakpoint values must be in px (e.g., '576px')."
        );
    }

    Ok((viewports, breakpoints))
}

/// Parses a CSS dimension value like "576px" into its numeric value.
fn parse_px_value(value: &str) -> Option<u32> {
    value
        .strip_suffix("px")
        .and_then(|v| v.trim().parse::<u32>().ok())
}

/// Extracts typography tokens from the configuration HashMap.
fn extract_types(tokens: &HashMap<String, TypographyToken>) -> Result<Vec<TypeEntry>> {
    let mut types = Vec::new();

    for (name, token) in tokens {
        let extensions = token
            .extensions
            .as_ref()
            .and_then(|e| e.ds.as_ref())
            .ok_or_else(|| anyhow::anyhow!("Token '{}' missing $extensions.ds", name))?;

        let group = extensions
            .group
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Token '{}' missing group", name))?
            .clone();

        let step = extensions
            .step
            .ok_or_else(|| anyhow::anyhow!("Token '{}' missing step", name))?;

        let responsive = extensions.responsive.clone().unwrap_or_default();
        let line_height = extensions.line_height.clone().unwrap_or_default();

        types.push(TypeEntry {
            name: name.clone(),
            group,
            step,
            responsive,
            line_height,
        });
    }

    Ok(types)
}

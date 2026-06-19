//! DTCG configuration loading and validation.
//!
//! This module handles parsing and validating DTCG-compliant YAML files
//! for typography, scales, and breakpoints.

use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

use super::models::{BreakpointsConfig, DtcgConfig, ScalesConfig};

/// Loads and parses a DTCG-compliant typography configuration file.
pub fn load(path: &Path) -> Result<DtcgConfig> {
    let contents = fs::read_to_string(path)
        .with_context(|| format!("Failed to read file: {}", path.display()))?;

    let config: DtcgConfig = serde_yaml::from_str(&contents).map_err(|e| {
        anyhow::anyhow!(
            "Failed to parse DTCG config: {}\n  Parse error: {}",
            path.display(),
            e
        )
    })?;

    validate(&config)?;
    Ok(config)
}

/// Loads scale presets from a separate DTCG-compliant file.
pub fn load_scales(path: &Path) -> Result<ScalesConfig> {
    let contents = fs::read_to_string(path)
        .with_context(|| format!("Failed to read scales file: {}", path.display()))?;

    let config: ScalesConfig = serde_yaml::from_str(&contents)
        .with_context(|| format!("Failed to parse scales config: {}", path.display()))?;

    Ok(config)
}

/// Loads breakpoint definitions from a separate DTCG-compliant file.
pub fn load_breakpoints(path: &Path) -> Result<BreakpointsConfig> {
    let contents = fs::read_to_string(path)
        .with_context(|| format!("Failed to read breakpoints file: {}", path.display()))?;

    let config: BreakpointsConfig = serde_yaml::from_str(&contents)
        .with_context(|| format!("Failed to parse breakpoints config: {}", path.display()))?;

    Ok(config)
}

/// Validates the DTCG configuration structure and required fields.
fn validate(config: &DtcgConfig) -> Result<()> {
    let extensions = config
        .typography
        .extensions
        .as_ref()
        .and_then(|e| e.ds.as_ref())
        .ok_or_else(|| anyhow::anyhow!("Missing $extensions.ds in typography group"))?;

    if extensions.scale.is_none() {
        anyhow::bail!(
            "Missing $extensions.ds.scale — specify a scale preset (e.g., 'major-third')"
        );
    }

    if extensions.base.is_none() {
        anyhow::bail!(
            "Missing $extensions.ds.base.fontSize — specify the base font size (e.g., '1.5rem')"
        );
    }

    if config.typography.tokens.is_empty() {
        anyhow::bail!("typography group must contain at least one token");
    }

    for (name, token) in &config.typography.tokens {
        let token_ext = token
            .extensions
            .as_ref()
            .and_then(|e| e.ds.as_ref())
            .ok_or_else(|| anyhow::anyhow!("Token '{}' missing $extensions.ds", name))?;

        if token_ext.group.is_none() {
            anyhow::bail!("Token '{}' missing $extensions.ds.group", name);
        }
        if token_ext.step.is_none() {
            anyhow::bail!("Token '{}' missing $extensions.ds.step", name);
        }
    }

    Ok(())
}

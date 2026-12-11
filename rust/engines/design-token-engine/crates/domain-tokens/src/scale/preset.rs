//! Configured scale expansion and validation, independent of delivery format.
use super::{ScaleConfig, ScaleGenerator, TypographyGenerator};
use crate::ast::{DimensionValue, FontFamilyValue, TokenRegistry};
use anyhow::{Context, Result};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct GenerateConfig {
    pub strategy: String,
    pub scale: String,
    pub base_value: f64,
    pub base_unit: String,
    pub steps: HashMap<String, f64>,
    pub font_family: Option<Vec<String>>,
    pub responsive: Option<HashMap<String, f64>>,
}

/// Minimum number of steps a typography scale must define.
///
/// Shared with the `validate` command's generation-config guard.
const MIN_TYPOGRAPHY_STEPS: usize = 8;

pub fn generate_configured(gen_config: &GenerateConfig) -> Result<TokenRegistry> {
    ensure_supported_generation_strategy(&gen_config.strategy, "")?;
    ensure_minimum_typography_steps(gen_config, "")?;
    let ratio = resolve_scale_ratio(&gen_config.scale)
        .with_context(|| format!("Invalid typography scale '{}'", gen_config.scale))?;

    let config = ScaleConfig {
        ratio,
        base: DimensionValue {
            value: gen_config.base_value,
            unit: gen_config.base_unit.clone(),
        },
        steps: gen_config.steps.clone(),
        font_family: gen_config
            .font_family
            .as_ref()
            .map(|f| FontFamilyValue::Multiple(f.clone())),
        font_weights: None,
        line_heights: None,
        viewports: gen_config.responsive.as_ref().map(|multipliers| {
            let mut names: Vec<_> = multipliers.keys().cloned().collect();
            names.sort();
            names
        }),
        responsive: gen_config.responsive.clone(),
        step_responsive: None,
    };

    ScaleGenerator::new(config)
        .generate()
        .context("Scale generation failed")
}

/// Resolves a scale name or numeric string to a ratio (`f64`).
///
/// Shared with the `validate` command's generation-config guard.
pub fn resolve_scale_ratio(scale: &str) -> Result<f64> {
    TypographyGenerator::preset_ratio(scale).or_else(|_| {
        scale
            .parse::<f64>()
            .context("Scale must be a valid preset name or numeric ratio")
    })
}

/// Ensures the generation strategy is one the pipeline supports.
fn ensure_supported_generation_strategy(strategy: &str, domain_name: &str) -> Result<()> {
    if !matches!(strategy, "scale" | "modular-scale") {
        anyhow::bail!(
            "Unsupported generation strategy for '{}': {}",
            domain_name,
            strategy
        );
    }
    Ok(())
}

/// Ensures a typography scale defines at least `MIN_TYPOGRAPHY_STEPS` steps.
fn ensure_minimum_typography_steps(gen_config: &GenerateConfig, domain_name: &str) -> Result<()> {
    if gen_config.steps.len() < MIN_TYPOGRAPHY_STEPS {
        anyhow::bail!(
            "Typography generation for '{}' requires at least {} steps; found {}",
            domain_name,
            MIN_TYPOGRAPHY_STEPS,
            gen_config.steps.len()
        );
    }
    Ok(())
}

/// Validates a generation config the same way the build pipeline enforces it,
/// without running generation. Shared by the `validate` command so the two
/// commands agree on which configs are acceptable.
pub fn validate_generate_config(domain_name: &str, gen_config: &GenerateConfig) -> Result<()> {
    ensure_supported_generation_strategy(&gen_config.strategy, domain_name)?;
    ensure_minimum_typography_steps(gen_config, domain_name)?;

    let ratio = resolve_scale_ratio(&gen_config.scale)?;
    if ratio <= 0.0 {
        anyhow::bail!("Scale ratio must be greater than 0; found {}", ratio);
    }

    Ok(())
}

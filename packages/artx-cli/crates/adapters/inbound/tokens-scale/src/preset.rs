//! Generation subsystem — turns a `generate` preset into a DTCG token file.
//!
//! This is the pre-step that runs _before_ the main token pipeline: it expands a
//! modular-scale/typography preset into a concrete `TokenRegistry` written to the
//! domain's `source.config` path. It owns the scale/ratio/strategy/steps guards
//! and the nested-DTCG YAML serialization.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::{ScaleConfig, ScaleGenerator, TypographyGenerator};
use anyhow::{Context, Result};
use artx_application_tokens::ports::{MissingGenerationTarget, TokenGenerator};
use artx_domain_tokens::ast::{
    DimensionValue, FontFamilyValue, TokenRegistry, TokenType, TokenValue,
};
use artx_port_outbound::FileSink;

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

/// Configured generation and source delivery, separate from subsequent ingestion.
pub struct PresetTokenGenerator {
    pub config: GenerateConfig,
    pub output_path: Option<PathBuf>,
    pub sink: Arc<dyn FileSink>,
    pub include_metadata: bool,
}

impl TokenGenerator for PresetTokenGenerator {
    fn generate(&self) -> Result<HashMap<String, String>> {
        let target = self.output_path.as_deref().ok_or(MissingGenerationTarget)?;
        run_generation(&self.config, target, self.sink.as_ref())?;
        let mut metadata = HashMap::new();
        if self.include_metadata {
            metadata.insert("scale_name".into(), self.config.scale.clone());
            metadata.insert(
                "scale_ratio".into(),
                resolve_scale_ratio(&self.config.scale)?.to_string(),
            );
            metadata.insert(
                "scale_base".into(),
                format!("{}{}", self.config.base_value, self.config.base_unit),
            );
        }
        Ok(metadata)
    }
}

/// Minimum number of steps a typography scale must define.
///
/// Shared with the `validate` command's generation-config guard.
const MIN_TYPOGRAPHY_STEPS: usize = 8;

/// Generates tokens from a scale preset and writes them to `output_path`
/// through the `FileSink` port (all I/O goes through adapters).
fn run_generation(
    gen_config: &GenerateConfig,
    output_path: &Path,
    sink: &dyn FileSink,
) -> Result<()> {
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

    let batch = ScaleGenerator::new(config)
        .generate()
        .context("Scale generation failed")?;
    let yaml = serialize_generated_batch(&batch)?;

    sink.ensure_dir(output_path).with_context(|| {
        format!(
            "Failed to ensure directory for generated tokens: {}",
            output_path.display()
        )
    })?;
    sink.write(output_path, &yaml).with_context(|| {
        format!(
            "Failed to write generated tokens: {}",
            output_path.display()
        )
    })?;

    Ok(())
}

/// Resolves a scale name or numeric string to a ratio (`f64`).
///
/// Shared with the `validate` command's generation-config guard.
fn resolve_scale_ratio(scale: &str) -> Result<f64> {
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

/// Serializes a generated `TokenRegistry` into a nested DTCG YAML document.
fn serialize_generated_batch(batch: &TokenRegistry) -> Result<String> {
    let mut root = serde_yaml::Mapping::new();

    for token in &batch.tokens {
        insert_generated_token(&mut root, &token.path, &token.token_type, &token.value)?;
    }

    serde_yaml::to_string(&root).context("Failed to serialize generated batch")
}

/// Inserts a single token into a nested DTCG YAML mapping by its dotted path.
fn insert_generated_token(
    root: &mut serde_yaml::Mapping,
    path: &str,
    token_type: &TokenType,
    value: &TokenValue,
) -> Result<()> {
    let parts: Vec<&str> = path.split('.').collect();
    if parts.is_empty() {
        return Ok(());
    }

    let mut current = root;
    for part in &parts[..parts.len() - 1] {
        let key = serde_yaml::Value::String((*part).to_string());
        if !current.contains_key(&key) {
            current.insert(
                key.clone(),
                serde_yaml::Value::Mapping(serde_yaml::Mapping::new()),
            );
        }
        current = current
            .get_mut(&key)
            .and_then(serde_yaml::Value::as_mapping_mut)
            .context("Failed to build generated token structure")?;
    }

    let mut token_map = serde_yaml::Mapping::new();
    token_map.insert(
        serde_yaml::Value::String("$type".to_string()),
        serde_yaml::Value::String(match token_type {
            TokenType::Dimension => "dimension".to_string(),
            TokenType::Number => "number".to_string(),
            _ => "string".to_string(),
        }),
    );
    token_map.insert(
        serde_yaml::Value::String("$value".to_string()),
        token_value_to_yaml(value),
    );

    current.insert(
        serde_yaml::Value::String(parts[parts.len() - 1].to_string()),
        serde_yaml::Value::Mapping(token_map),
    );

    Ok(())
}

/// Renders a `TokenValue` as a YAML scalar for a generated token's `$value`.
fn token_value_to_yaml(value: &TokenValue) -> serde_yaml::Value {
    match value {
        TokenValue::Dimension(dimension) => {
            serde_yaml::Value::String(format!("{}{}", dimension.value, dimension.unit))
        }
        TokenValue::Number(number) => {
            serde_yaml::to_value(number).unwrap_or(serde_yaml::Value::Null)
        }
        TokenValue::String(string) => serde_yaml::Value::String(string.clone()),
        _ => serde_yaml::Value::String(String::new()),
    }
}

//! Generation subsystem — turns a `generate` preset into a DTCG token file.
//!
//! This is the pre-step that runs _before_ the main token pipeline: it expands a
//! modular-scale/typography preset into a concrete `TokenRegistry` written to the
//! domain's `source.config` path. The domain owns the scale calculation and
//! validation; this adapter handles metadata, YAML serialization and delivery.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use application_tokens::ports::{MissingGenerationTarget, TokenGenerator};
use domain_tokens::ast::{TokenRegistry, TokenType, TokenValue};
use domain_tokens::scale::preset::{generate_configured, resolve_scale_ratio, GenerateConfig};
use port_outbound::FileSink;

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

/// Generates tokens from a scale preset and writes them to `output_path`
/// through the `FileSink` port (all I/O goes through adapters).
fn run_generation(
    gen_config: &GenerateConfig,
    output_path: &Path,
    sink: &dyn FileSink,
) -> Result<()> {
    let batch = generate_configured(gen_config)?;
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

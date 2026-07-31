//! Generate command — produces DTCG tokens from scale presets.
//!
//! # Usage
//!
//! ```sh
//! artx generate typography                  # Generate from config, save to tokens file
//! artx generate typography --stdout         # Print to stdout
//! artx generate typography --format json    # Output as JSON instead of YAML
//! ```

use crate::container::Container;
use anyhow::{Context, Result};
use std::fs;

use artx_adapter_tokens_scale::{ScaleConfig, ScaleGeneratorAdapter, TypographyGenerator};
use artx_domain_tokens::ast::{DimensionValue, TokenRegistry, TokenType, TokenValue};
use artx_port_inbound::TokenSource;

/// Generate command options.
pub struct GenerateOptions {
    /// Domain to generate (e.g., "typography")
    pub domain: String,

    /// Output file format (json, yaml)
    pub format: Option<String>,

    /// Print to stdout instead of writing file
    pub stdout: bool,

    /// Suppress success messages
    pub quiet: bool,
}

/// Executes the generate command.
///
/// Currently supports typography domain with major-third scale as a demo.
pub fn execute(_container: &Container, options: GenerateOptions) -> Result<()> {
    match options.domain.as_str() {
        "typography" => generate_typography(&options)?,
        domain => anyhow::bail!("Domain not yet supported: {}", domain),
    }

    Ok(())
}

fn generate_typography(options: &GenerateOptions) -> Result<()> {
    let config = ScaleConfig {
        ratio: TypographyGenerator::preset_ratio("major-third")?,
        base: DimensionValue {
            value: 1.0,
            unit: "rem".to_string(),
        },
        steps: [
            ("caption".to_string(), -2.0),
            ("body".to_string(), 0.0),
            ("heading".to_string(), 2.0),
            ("display".to_string(), 3.0),
        ]
        .into_iter()
        .collect(),
        font_family: None,
        font_weights: None,
        line_heights: Some(
            [
                ("caption".to_string(), 1.4),
                ("body".to_string(), 1.6),
                ("heading".to_string(), 1.3),
                ("display".to_string(), 1.1),
            ]
            .into_iter()
            .collect(),
        ),
        viewports: Some(vec!["sm".to_string(), "md".to_string(), "lg".to_string()]),
        responsive: Some(
            [
                ("sm".to_string(), 1.0),
                ("md".to_string(), 1.067),
                ("lg".to_string(), 1.15),
            ]
            .into_iter()
            .collect(),
        ),
        breakpoints: None,
        step_responsive: None,
    };

    let adapter = ScaleGeneratorAdapter { config };
    let batch = adapter
        .parse("")
        .context("Failed to generate typography tokens")?;

    let output_format = options.format.as_deref().unwrap_or("yaml");
    let output_str = match output_format {
        "json" => serialize_json(&batch)?,
        _ => serialize_yaml(&batch)?,
    };

    // Output result
    if options.stdout {
        println!("{}", output_str);
    } else {
        let output_path = format!("tokens/typography.tokens.{}", output_format);
        fs::write(&output_path, output_str).context("Failed to write token file")?;

        if !options.quiet {
            println!("✓ Generated {}", output_path);
        }
    }

    Ok(())
}

fn serialize_json(batch: &TokenRegistry) -> Result<String> {
    let value = build_nested_value(batch)?;
    serde_json::to_string_pretty(&value).context("Failed to serialize generated JSON")
}

fn serialize_yaml(batch: &TokenRegistry) -> Result<String> {
    let value = build_nested_value(batch)?;
    serde_yaml::to_string(&value).context("Failed to serialize generated YAML")
}

fn build_nested_value(batch: &TokenRegistry) -> Result<serde_json::Value> {
    let mut root = serde_json::Map::new();
    for token in &batch.tokens {
        insert_token(&mut root, &token.path, &token.token_type, &token.value)?;
    }
    Ok(serde_json::Value::Object(root))
}

fn insert_token(
    root: &mut serde_json::Map<String, serde_json::Value>,
    path: &str,
    token_type: &TokenType,
    value: &TokenValue,
) -> Result<()> {
    let parts: Vec<&str> = path.split('.').collect();
    let mut current = root;

    for part in &parts[..parts.len() - 1] {
        current = current
            .entry((*part).to_string())
            .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()))
            .as_object_mut()
            .context("Failed to build generated token structure")?;
    }

    current.insert(
        parts[parts.len() - 1].to_string(),
        serde_json::json!({
            "$type": match token_type {
                TokenType::Dimension => "dimension",
                TokenType::Number => "number",
                _ => "string",
            },
            "$value": match value {
                TokenValue::Dimension(dimension) => serde_json::json!({
                    "value": dimension.value,
                    "unit": dimension.unit,
                }),
                TokenValue::Number(number) => serde_json::json!(number),
                TokenValue::String(string) => serde_json::json!(string),
                _ => serde_json::Value::Null,
            }
        }),
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_options_create() {
        let opts = GenerateOptions {
            domain: "typography".to_string(),
            format: Some("json".to_string()),
            stdout: true,
            quiet: false,
        };

        assert_eq!(opts.domain, "typography");
        assert_eq!(opts.format, Some("json".to_string()));
        assert!(opts.stdout);
    }
}

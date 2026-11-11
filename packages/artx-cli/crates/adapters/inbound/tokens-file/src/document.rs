//! Legacy registry and nested-token document shapes for standalone commands.

use anyhow::{Context, Result};
use artx_application_tokens::ports::{DocumentFormat, TokenSerializer};
use artx_application_tokens::TokenLoader;
use artx_domain_tokens::ast::{TokenRegistry, TokenType, TokenValue};
use artx_port_inbound::TokenSource;
use std::path::PathBuf;
use std::sync::Arc;

pub struct DocumentTokenLoader {
    pub parser: Arc<dyn TokenSource>,
    pub path: PathBuf,
    pub context: Option<String>,
}

impl TokenLoader for DocumentTokenLoader {
    fn load(&self, _: &[String]) -> Result<TokenRegistry> {
        let result = crate::parse_file_with_source(self.parser.as_ref(), &self.path);
        match &self.context {
            Some(context) => result.context(context.clone()),
            None => result,
        }
    }

    fn name(&self) -> &'static str {
        "file"
    }
}

pub struct RegistrySerializer;

impl TokenSerializer for RegistrySerializer {
    fn serialize(&self, tokens: &TokenRegistry, format: DocumentFormat) -> Result<String> {
        match format {
            DocumentFormat::Json => {
                serde_json::to_string_pretty(tokens).context("Failed to serialize to JSON")
            }
            DocumentFormat::Yaml => {
                serde_yaml::to_string(tokens).context("Failed to serialize to YAML")
            }
        }
    }
}

pub struct NestedTokenSerializer;

impl TokenSerializer for NestedTokenSerializer {
    fn serialize(&self, tokens: &TokenRegistry, format: DocumentFormat) -> Result<String> {
        let mut root = serde_json::Map::new();
        for token in &tokens.tokens {
            insert_token(&mut root, &token.path, &token.token_type, &token.value)?;
        }
        let value = serde_json::Value::Object(root);
        match format {
            DocumentFormat::Json => {
                serde_json::to_string_pretty(&value).context("Failed to serialize generated JSON")
            }
            DocumentFormat::Yaml => {
                serde_yaml::to_string(&value).context("Failed to serialize generated YAML")
            }
        }
    }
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
                    "value": dimension.value, "unit": dimension.unit,
                }),
                TokenValue::Number(number) => serde_json::json!(number),
                TokenValue::String(string) => serde_json::json!(string),
                _ => serde_json::Value::Null,
            }
        }),
    );
    Ok(())
}

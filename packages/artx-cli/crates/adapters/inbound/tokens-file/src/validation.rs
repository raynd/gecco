//! Configured file validation retrieval; no generated source writes.

use crate::{parse_file_with_source, FileTokenLoader};
use anyhow::{bail, Context, Result};
use artx_application_tokens::ports::{ValidationCheck, ValidationSource};
use artx_domain_tokens::TokenRegistry;
use std::path::{Path, PathBuf};

pub struct FileValidationSource {
    pub domain: String,
    pub input: FileTokenLoader,
    pub allow_missing: bool,
    pub check_typography_root: bool,
}

impl ValidationSource for FileValidationSource {
    fn preflight(&self) -> Result<()> {
        if let Some(path) = &self.input.resolver {
            if !path.exists() {
                bail!(
                    "Resolver document not found for '{}': {}",
                    self.domain,
                    path.display()
                );
            }
            return Ok(());
        }
        if !self.allow_missing && !self.input.config.as_ref().is_some_and(|path| path.exists()) {
            bail!(
                "Source config file not found for '{}': {}",
                self.domain,
                self.input
                    .config
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "<none>".into())
            );
        }
        for path in &self.input.overrides {
            if !path.exists() {
                bail!(
                    "Override file not found for '{}': {}",
                    self.domain,
                    path.display()
                );
            }
        }
        if self.check_typography_root {
            if let Some(path) = self.input.config.as_ref().filter(|path| path.exists()) {
                validate_typography_root_type_safety(path)?;
                for path in &self.input.overrides {
                    validate_typography_root_type_safety(path)?;
                }
            }
        }
        Ok(())
    }

    fn needs_viewport_order(&self) -> bool {
        self.input.resolver.is_some()
    }

    fn load(&self, order: &[String]) -> Result<Option<TokenRegistry>> {
        if let Some(path) = &self.input.resolver {
            return crate::resolver::resolve_responsive(path, &self.input.viewport_modifier, order)
                .with_context(|| format!("Failed to resolve {}", path.display()))
                .map(Some);
        }
        let Some(path) = self.input.config.as_ref().filter(|path| path.exists()) else {
            return Ok(None);
        };
        self.parse_and_merge(path)
            .with_context(|| format!("Failed to parse {}", path.display()))
            .map(Some)
    }
}

impl FileValidationSource {
    fn parse_and_merge(&self, path: &Path) -> Result<TokenRegistry> {
        let mut tokens = parse_file_with_source(self.input.parser.as_ref(), path)
            .with_context(|| format!("Failed to parse {}", path.display()))?;
        for path in &self.input.overrides {
            let overrides = parse_file_with_source(self.input.parser.as_ref(), path)
                .with_context(|| format!("Failed to parse {}", path.display()))?;
            tokens = artx_domain_tokens::merge_override(tokens, overrides);
        }
        Ok(tokens)
    }
}

pub struct RequiredFileCheck {
    pub path: PathBuf,
    pub diagnostic: String,
}

impl ValidationCheck for RequiredFileCheck {
    fn check(&self) -> Result<()> {
        if !self.path.exists() {
            bail!("{}", self.diagnostic);
        }
        Ok(())
    }
}

fn validate_typography_root_type_safety(path: &Path) -> Result<()> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read {}", path.display()))?;
    let invalid = if let Ok(root) = serde_json::from_str::<serde_json::Value>(&content) {
        root.as_object().is_some_and(|root| {
            root.get("$type").and_then(|value| value.as_str()) == Some("typography")
                && root.contains_key("font")
        })
    } else {
        let root: serde_yaml::Value = serde_yaml::from_str(&content)
            .with_context(|| format!("Failed to parse {}", path.display()))?;
        root.as_mapping().is_some_and(|root| {
            root.get(serde_yaml::Value::String("$type".into()))
                .and_then(|value| value.as_str())
                == Some("typography")
                && root.contains_key(serde_yaml::Value::String("font".into()))
        })
    };
    if invalid {
        bail!("Invalid root '$type: typography' in '{}': mixed files must not set root typography type when containing 'font' tokens", path.display());
    }
    Ok(())
}

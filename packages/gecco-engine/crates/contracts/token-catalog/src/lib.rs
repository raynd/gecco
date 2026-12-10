//! Versioned artifact contract shared by the token and component compilers.
//!
//! The contract intentionally contains no token-domain or component-domain
//! types. Token compiler adapters produce it; component compiler adapters
//! consume it.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "gecco/token-catalog/1";
pub const VERSION: u32 = 1;
pub const STATIC_SCOPE: &str = "static";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TokenCatalog {
    pub schema: String,
    pub version: u32,
    pub domain: String,
    #[serde(default)]
    pub viewports: Vec<String>,
    pub tokens: BTreeMap<String, CatalogToken>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogToken {
    pub token_type: String,
    /// CSS-oriented string projections keyed by `static` or viewport name.
    /// This component-integration artifact is not a lossless DTCG export.
    pub values: BTreeMap<String, String>,
}

impl TokenCatalog {
    pub fn empty() -> Self {
        Self {
            schema: SCHEMA.to_string(),
            version: VERSION,
            domain: String::new(),
            viewports: Vec::new(),
            tokens: BTreeMap::new(),
        }
    }

    /// Resolve at the selected viewport, inheriting from earlier viewports.
    /// Static values are the final fallback when no responsive value exists.
    pub fn resolve(&self, path: &str, viewport: Option<&str>) -> Option<(&str, &str)> {
        let token = self.tokens.get(path)?;
        let requested = viewport.or_else(|| self.viewports.first().map(String::as_str));
        if let Some(requested) = requested {
            let end = self.viewports.iter().position(|name| name == requested)?;
            for name in self.viewports[..=end].iter().rev() {
                if let Some(value) = token.values.get(name) {
                    return Some((value, &token.token_type));
                }
            }
        }
        token
            .values
            .get(STATIC_SCOPE)
            .map(|value| (value.as_str(), token.token_type.as_str()))
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema != SCHEMA || self.version != VERSION {
            return Err(format!(
                "unsupported token catalog schema/version: {} version {}",
                self.schema, self.version
            ));
        }
        if self
            .viewports
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != self.viewports.len()
        {
            return Err("token catalog contains duplicate viewports".to_string());
        }
        for (path, token) in &self.tokens {
            if path.is_empty() || token.values.is_empty() {
                return Err(format!("invalid token catalog entry at {path:?}"));
            }
            for scope in token.values.keys() {
                if scope != STATIC_SCOPE && !self.viewports.contains(scope) {
                    return Err(format!("token {path:?} uses undeclared viewport {scope:?}"));
                }
            }
        }
        Ok(())
    }
}

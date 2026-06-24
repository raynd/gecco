//! Token registry.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::resolved::ResolvedToken;
use super::token::TokenType;

/// Central agnostic token collection — resolved and ready for processing/rendering.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenRegistry {
    /// Flattened list of resolved tokens
    pub tokens: Vec<ResolvedToken>,
    /// Optional metadata (scale, breakpoints, etc.)
    pub metadata: HashMap<String, String>,
}

/// Backward-compatible alias kept during Phase 3 migration.
pub type ResolvedTokenBatch = TokenRegistry;

impl TokenRegistry {
    /// Create a new empty registry.
    pub fn new() -> Self {
        Self {
            tokens: Vec::new(),
            metadata: HashMap::new(),
        }
    }

    /// Get all tokens of a specific type.
    pub fn tokens_by_type(&self, token_type: TokenType) -> Vec<&ResolvedToken> {
        self.tokens
            .iter()
            .filter(|t| t.token_type == token_type)
            .collect()
    }

    /// Get tokens by path prefix.
    pub fn tokens_by_prefix(&self, prefix: &str) -> Vec<&ResolvedToken> {
        self.tokens
            .iter()
            .filter(|t| t.path.starts_with(prefix))
            .collect()
    }

    /// Add a resolved token to the registry.
    pub fn add(&mut self, token: ResolvedToken) {
        self.tokens.push(token);
    }

    /// Read-only token slice.
    pub fn tokens(&self) -> &[ResolvedToken] {
        &self.tokens
    }

    /// API alias.
    pub fn by_type(&self, token_type: TokenType) -> Vec<&ResolvedToken> {
        self.tokens_by_type(token_type)
    }

    /// API alias.
    pub fn by_prefix(&self, prefix: &str) -> Vec<&ResolvedToken> {
        self.tokens_by_prefix(prefix)
    }

    /// Resolve aliases/references in-place.
    pub fn resolve_aliases(&mut self) -> anyhow::Result<()> {
        crate::domain::resolver::resolve_aliases_in_place(self)
    }

    /// Evaluate expression-capable token values in-place.
    ///
    /// Phase 8 scaffolds this API so the pipeline can add an explicit
    /// expression-evaluation stage without breaking callers.
    pub fn evaluate_expressions(&mut self) -> anyhow::Result<()> {
        Ok(())
    }
}

impl Default for TokenRegistry {
    fn default() -> Self {
        Self::new()
    }
}

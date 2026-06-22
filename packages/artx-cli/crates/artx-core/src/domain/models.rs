//! Domain models — pure data structures.
//!
//! These models represent the domain's view of design tokens.
//! They have no knowledge of file formats (YAML, JSON) or output formats (CSS, SCSS).
//!
use serde::{Serialize, Deserialize};

/// Whether a token varies per viewport or is global.
///
/// - **Static:** Same value everywhere (e.g., colors, font-weights)
/// - **Responsive:** Varies per viewport (e.g., font-size at breakpoints)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TokenScope {
    /// Same value everywhere
    Static,
    /// Varies per viewport
    Responsive { viewport: String },
}

/// A single computed design token — universal output of any domain.
///
/// This replaces `ComputedToken` with a generic model suitable for any domain.
/// A typography token with `font-size` and `line-height` becomes TWO tokens.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Token {
    /// Token name (e.g., "body-copy", "primary", "md")
    pub name: String,

    /// Semantic group (e.g., "heading", "brand", "inset")
    pub group: String,

    /// CSS property (e.g., "font-size", "value", "padding")
    pub property: String,

    /// Computed CSS-ready value (e.g., "1.5rem", "#6366f1", "16px")
    pub value: String,

    /// Scope: static (global) or responsive (per-viewport)
    pub scope: TokenScope,
}

/// A batch of computed tokens from any domain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenBatch {
    /// All tokens in this batch
    pub tokens: Vec<Token>,
}

impl TokenBatch {
    /// Create a new token batch.
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }

    /// Get all static tokens (non-responsive).
    pub fn static_tokens(&self) -> impl Iterator<Item = &Token> {
        self.tokens.iter().filter(|t| t.scope == TokenScope::Static)
    }

    /// Get all responsive tokens.
    pub fn responsive_tokens(&self) -> impl Iterator<Item = &Token> {
        self.tokens
            .iter()
            .filter(|t| matches!(t.scope, TokenScope::Responsive { .. }))
    }

    /// Check if this batch contains any responsive tokens.
    pub fn has_responsive_tokens(&self) -> bool {
        self.tokens
            .iter()
            .any(|t| matches!(t.scope, TokenScope::Responsive { .. }))
    }

    /// Check if this batch is empty.
    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }
}

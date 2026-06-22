//! Domain models — pure data structures.
//!
//! These models represent the domain's view of design tokens.
//! They have no knowledge of file formats (YAML, JSON) or output formats (CSS, SCSS).
//!
//! # Data Flow
//!
//! ```text
//! Source Adapter          Domain                    Renderer Adapter
//! ──────────────          ──────                    ────────────────
//! YAML/Figma/etc    →    TypographyInput    →     ComputedToken[]    →    CSS/SCSS/etc
//! (adapter concern)      (domain input)           (domain output)        (adapter concern)
//! ```

use std::collections::HashMap;
use serde::{Serialize, Deserialize};

/// A typography token definition with scale position and responsive behavior.
///
/// Each token represents a named type style (e.g., "body-copy", "heading-1")
/// with its position in the modular scale and per-viewport adjustments.
#[derive(Debug, Clone)]
pub struct TypeDefinition {
    /// Token name (e.g., "body-copy", "trafalgar")
    pub name: String,

    /// Semantic group (e.g., "body", "heading", "display")
    pub group: String,

    /// Position in the modular scale.
    /// - 0 = base size
    /// - Positive = larger (headings)
    /// - Negative = smaller (captions)
    pub step: i32,

    /// Per-viewport responsive multipliers.
    /// Applied after scale computation: `fontSize = base × scale^step × multiplier`
    pub responsive: HashMap<String, f64>,

    /// Per-viewport line heights.
    /// Uses mobile-first cascade: missing viewports inherit from previous.
    pub line_height: HashMap<String, f64>,
}

/// Complete input for typography computation.
///
/// This is the domain's input contract. Any source adapter (YAML, Figma, etc.)
/// must produce this structure with all references resolved.
#[derive(Debug)]
pub struct TypographyInput {
    /// Base font size at step 0 (e.g., "1.5rem")
    pub base_font_size: String,

    /// Modular scale ratio (e.g., 1.25 for major-third)
    pub scale: f64,

    /// Typography token definitions
    pub types: Vec<TypeDefinition>,

    /// Ordered viewport names (smallest first for mobile-first cascade)
    pub viewports: Vec<String>,

    /// Breakpoint values by viewport name (e.g., {"vpm": "768px"})
    pub breakpoints: HashMap<String, String>,
}

/// A computed token for a single type at a single viewport.
///
/// This is the domain's output. Renderers receive these and format them
/// into CSS, SCSS, JS, or other output formats.
///
/// **Note:** Kept for backwards compatibility during migration.
/// New domains should use `Token` + `TokenBatch`.
#[derive(Debug, Clone)]
pub struct ComputedToken {
    /// Token name
    pub name: String,

    /// Semantic group
    pub group: String,

    /// Viewport this token applies to
    pub viewport: String,

    /// Computed font size as a CSS value (e.g., "2.34rem")
    pub font_size: String,

    /// Line height multiplier
    pub line_height: f64,
}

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

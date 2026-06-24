//! W3C DTCG 2025.10 canonical token types.
//!
//! This module defines the core token types from the Design Tokens Community Group spec,
//! providing a language-agnostic, tool-agnostic interchange format for design tokens.
//!
//! See: https://www.designtokens.org/tr/2025.10/format/

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

use crate::domain::format::format_number;

/// A design token following DTCG spec.
///
/// Tokens are organized hierarchically with metadata, typing, and optional extensions.
#[derive(Debug, Clone)]
pub struct Token {
    /// Token name/path in the hierarchy (e.g., "colors.primary.base")
    pub path: String,

    /// Token type indicator from the spec
    pub token_type: TokenType,

    /// The computed/resolved value (varies by type)
    pub value: TokenValue,

    /// Optional human-readable description
    pub description: Option<String>,

    /// Optional extensions (e.g., artx-specific metadata)
    pub extensions: Option<HashMap<String, String>>,
}

/// Union of all token value types from the DTCG spec.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TokenValue {
    Color(ColorValue),
    Dimension(DimensionValue),
    FontFamily(FontFamilyValue),
    FontWeight(FontWeightValue),
    Duration(DurationValue),
    CubicBezier(CubicBezierValue),
    Number(f64),
    String(String),
    Typography(TypographyValue),
    Shadow(ShadowValue),
    Border(BorderValue),
    Transition(TransitionValue),
    Gradient(GradientValue),
    StrokeStyle(StrokeStyleValue),
}

/// Token type from the DTCG spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TokenType {
    Color,
    Dimension,
    FontFamily,
    FontWeight,
    Duration,
    CubicBezier,
    Number,
    Typography,
    Shadow,
    Border,
    Transition,
    Gradient,
    StrokeStyle,
}

/// Color token value (spec: `{ colorSpace, components[], alpha?, hex? }`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ColorValue {
    /// Object form with colorSpace and components
    Object {
        color_space: String,  // e.g., "srgb", "hsl", "lch"
        components: [f64; 3],
        alpha: Option<f64>,
        hex: Option<String>,
    },
    /// Hex string shorthand
    Hex(String),
}

/// Dimension token value (spec: `{ value: number, unit: "px"|"rem"|... }`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionValue {
    pub value: f64,
    pub unit: String,  // e.g., "px", "rem", "em", "%"
}

/// Font family token value (string or array of strings).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FontFamilyValue {
    Single(String),
    Multiple(Vec<String>),
}

/// Font weight token value (number or named string).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FontWeightValue {
    Number(u16),  // 1-1000
    Named(String),  // "normal", "bold", "100", etc.
}

/// Duration token value (spec: `{ value: number, unit: "ms"|"s" }`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DurationValue {
    pub value: f64,
    pub unit: String,  // "ms" or "s"
}

/// Cubic Bézier token value (spec: `[x1, y1, x2, y2]`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CubicBezierValue(pub [f64; 4]);

/// Typography composite token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypographyValue {
    pub font_family: Option<FontFamilyValue>,
    pub font_size: Option<DimensionValue>,
    pub font_weight: Option<FontWeightValue>,
    pub letter_spacing: Option<DimensionValue>,
    pub line_height: Option<f64>,
}

/// Shadow composite token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShadowValue {
    pub color: String,  // Color reference or value
    pub offset_x: DimensionValue,
    pub offset_y: DimensionValue,
    pub blur: DimensionValue,
    pub spread: Option<DimensionValue>,
}

/// Border composite token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BorderValue {
    pub color: String,  // Color reference or value
    pub width: DimensionValue,
    pub style: String,  // "solid", "dashed", etc.
}

/// Transition composite token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransitionValue {
    pub duration: DurationValue,
    pub delay: Option<DurationValue>,
    pub timing_function: String,  // Cubic Bézier or "ease", "ease-in", etc.
}

/// Gradient composite token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradientValue {
    pub stops: Vec<GradientStop>,
}

/// Single stop in a gradient.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradientStop {
    pub color: String,  // Color reference or value
    pub position: f64,  // 0-1 or 0-100%
}

/// Stroke style token value (string or object).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StrokeStyleValue {
    String(String),
    Object {
        dash_array: Option<Vec<f64>>,
        line_cap: Option<String>,
    },
}

/// A resolved token after alias/reference resolution.
///
/// This represents a token in its final computed form, ready for rendering.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedToken {
    /// Full hierarchical path (e.g., "colors.primary.base")
    pub path: String,

    /// Name segment (last component of path)
    pub name: String,

    /// Token type
    pub token_type: TokenType,

    /// Resolved value (no unresolved references)
    pub value: TokenValue,

    /// Optional viewport/mode for responsive tokens (artx extension)
    pub scope: Option<String>,

    /// Description
    pub description: Option<String>,
}

/// Central agnostic token collection — resolved and ready for processing/rendering.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenRegistry {
    /// Flattened list of resolved tokens
    pub tokens: Vec<ResolvedToken>,

    /// Optional metadata (scale, breakpoints, etc. from extensions)
    pub metadata: HashMap<String, String>,
}

/// Backward-compatible alias kept during Phase 3 migration.
pub type ResolvedTokenBatch = TokenRegistry;

impl TokenRegistry {
    /// Create a new empty batch.
    pub fn new() -> Self {
        Self {
            tokens: Vec::new(),
            metadata: HashMap::new(),
        }
    }

    /// Get all tokens of a specific type.
    pub fn tokens_by_type(&self, token_type: TokenType) -> Vec<&ResolvedToken> {
        self.tokens.iter().filter(|t| t.token_type == token_type).collect()
    }

    /// Get tokens by path prefix.
    pub fn tokens_by_prefix(&self, prefix: &str) -> Vec<&ResolvedToken> {
        self.tokens.iter().filter(|t| t.path.starts_with(prefix)).collect()
    }

    /// Add a resolved token to the registry.
    pub fn add(&mut self, token: ResolvedToken) {
        self.tokens.push(token);
    }

    /// Read-only token slice.
    pub fn tokens(&self) -> &[ResolvedToken] {
        &self.tokens
    }

    /// New API alias (Phase 3 naming).
    pub fn by_type(&self, token_type: TokenType) -> Vec<&ResolvedToken> {
        self.tokens_by_type(token_type)
    }

    /// New API alias (Phase 3 naming).
    pub fn by_prefix(&self, prefix: &str) -> Vec<&ResolvedToken> {
        self.tokens_by_prefix(prefix)
    }

    /// Resolve aliases/references in-place.
    pub fn resolve_aliases(&mut self) -> anyhow::Result<()> {
        let resolved = crate::domain::resolver::resolve_batch(self.clone())?;
        *self = resolved;
        Ok(())
    }
}

impl Default for TokenRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Convert DTCG ResolvedTokenBatch to legacy TokenBatch for backwards compatibility.
///
/// This adapter enables existing renderers to work with DTCG tokens during migration.
/// It treats each DTCG token as a single Token, using the token's `scope` for responsiveness.
///
/// # Deprecated
///
/// This function is part of the legacy rendering bridge and will be removed in v0.7.0.
/// Use domain handlers and direct renderer implementation with ProcessedTokens instead.
#[deprecated(since = "0.6.0", note = "Use domain handlers with ProcessedTokens directly")]
pub fn to_legacy_batch(resolved: &TokenRegistry) -> crate::domain::models::TokenBatch {
    use crate::domain::models::{Token, TokenBatch, TokenScope};

    let tokens: Vec<Token> = resolved
        .tokens
        .iter()
        .map(|t| {
            let value_str = match &t.value {
                TokenValue::String(s) => s.clone(),
                TokenValue::Number(n) => format_number(*n),
                TokenValue::Color(c) => match c {
                    ColorValue::Hex(h) => h.clone(),
                    ColorValue::Object { hex, .. } => hex.clone().unwrap_or_default(),
                },
                TokenValue::Dimension(d) => {
                    format!("{}{}", d.value, d.unit)
                }
                TokenValue::FontFamily(f) => match f {
                    FontFamilyValue::Single(s) => s.clone(),
                    FontFamilyValue::Multiple(items) => items.join(", "),
                },
                TokenValue::FontWeight(w) => match w {
                    FontWeightValue::Number(n) => n.to_string(),
                    FontWeightValue::Named(s) => s.clone(),
                },
                TokenValue::Duration(d) => format!("{}{}",d.value, d.unit),
                TokenValue::CubicBezier(c) => format!("cubic-bezier({}, {}, {}, {})", c.0[0], c.0[1], c.0[2], c.0[3]),
                TokenValue::Typography(_t) => "typography".to_string(), // Placeholder
                TokenValue::Shadow(_s) => "shadow".to_string(), // Placeholder
                TokenValue::Border(_b) => "border".to_string(), // Placeholder
                TokenValue::Transition(_tr) => "transition".to_string(), // Placeholder
                TokenValue::Gradient(_g) => "gradient".to_string(), // Placeholder
                TokenValue::StrokeStyle(_s) => "stroke-style".to_string(), // Placeholder
            };

            let mut parts: Vec<&str> = t.path.split('.').collect();
            if matches!(parts.first(), Some(part) if part.starts_with("order-")) {
                parts.remove(0);
            }

            let (group, name, property, scope) = match parts.as_slice() {
                [group, _name, _viewport, _property, ..] => (
                    (*group).to_string(),
                    parts[1..parts.len() - 2].join("."),
                    parts[parts.len() - 1].to_string(),
                    TokenScope::Responsive {
                        viewport: parts[parts.len() - 2].to_string(),
                    },
                ),
                [group, name, property] => (
                    (*group).to_string(),
                    (*name).to_string(),
                    (*property).to_string(),
                    TokenScope::Static,
                ),
                [group, name] => (
                    (*group).to_string(),
                    (*name).to_string(),
                    "value".to_string(),
                    TokenScope::Static,
                ),
                [name] => (
                    String::new(),
                    (*name).to_string(),
                    "value".to_string(),
                    TokenScope::Static,
                ),
                _ => (
                    String::new(),
                    t.path.clone(),
                    "value".to_string(),
                    TokenScope::Static,
                ),
            };

            Token {
                name,
                group,
                property,
                value: value_str,
                scope,
            }
        })
        .collect();

    TokenBatch::new(tokens)
}

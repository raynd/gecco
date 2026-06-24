//! DTCG compatibility shim.
//!
//! Phase 3 moved concrete model definitions into `crate::model::*`.
//! This module keeps legacy import paths working during migration.

use crate::domain::format::format_number;

pub use crate::model::{
    BorderValue, ColorValue, CubicBezierValue, DimensionValue, DurationValue, FontFamilyValue,
    FontWeightValue, GradientStop, GradientValue, ResolvedToken, ResolvedTokenBatch, ShadowValue,
    StrokeStyleValue, Token, TokenRegistry, TokenType, TokenValue, TransitionValue,
    TypographyValue,
};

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

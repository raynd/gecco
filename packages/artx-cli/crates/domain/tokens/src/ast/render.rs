//! Rendering projection model.
//!
//! Converts `TokenRegistry` into renderer-oriented tokens used by outbound
//! adapters without relying on legacy `domain::models`.

use serde::{Deserialize, Serialize};

use crate::resolve::format::format_number;

use super::registry::TokenRegistry;
use super::token::{
    ColorValue, FontFamilyValue, FontWeightValue, TokenValue,
};

/// Scope of a render token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RenderScope {
    /// Same value everywhere.
    Static,
    /// Value changes by viewport.
    Responsive { viewport: String },
}

/// Flat renderer-oriented token shape.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderToken {
    pub name: String,
    pub group: String,
    pub property: String,
    pub value: String,
    pub scope: RenderScope,
}

/// Projects resolved tokens into renderer-oriented tokens.
pub fn project_registry_tokens(registry: &TokenRegistry) -> Vec<RenderToken> {
    registry
        .tokens
        .iter()
        .map(|token| {
            let value = match &token.value {
                TokenValue::String(s) => s.clone(),
                TokenValue::Number(n) => format_number(*n),
                TokenValue::Color(c) => match c {
                    ColorValue::Hex(hex) => hex.clone(),
                    ColorValue::Object { hex, .. } => hex.clone().unwrap_or_default(),
                },
                TokenValue::Dimension(d) => format!("{}{}", d.value, d.unit),
                TokenValue::FontFamily(f) => match f {
                    FontFamilyValue::Single(s) => s.clone(),
                    FontFamilyValue::Multiple(items) => items.join(", "),
                },
                TokenValue::FontWeight(w) => match w {
                    FontWeightValue::Number(n) => n.to_string(),
                    FontWeightValue::Named(s) => s.clone(),
                },
                TokenValue::Duration(d) => format!("{}{}", d.value, d.unit),
                TokenValue::CubicBezier(c) => {
                    format!("cubic-bezier({}, {}, {}, {})", c.0[0], c.0[1], c.0[2], c.0[3])
                }
                TokenValue::Typography(_) => "typography".to_string(),
                TokenValue::Shadow(_) => "shadow".to_string(),
                TokenValue::Border(_) => "border".to_string(),
                TokenValue::Transition(_) => "transition".to_string(),
                TokenValue::Gradient(_) => "gradient".to_string(),
                TokenValue::StrokeStyle(_) => "stroke-style".to_string(),
            };

            let mut parts: Vec<&str> = token.path.split('.').collect();
            if matches!(parts.first(), Some(part) if part.starts_with("order-")) {
                parts.remove(0);
            }

            let parsed = match parts.as_slice() {
                [group, _name, _viewport, _property, ..] => (
                    (*group).to_string(),
                    parts[1..parts.len() - 2].join("."),
                    parts[parts.len() - 1].to_string(),
                    Some(parts[parts.len() - 2].to_string()),
                ),
                [group, name, property] => (
                    (*group).to_string(),
                    (*name).to_string(),
                    (*property).to_string(),
                    None,
                ),
                [group, name] => (
                    (*group).to_string(),
                    (*name).to_string(),
                    "value".to_string(),
                    None,
                ),
                [name] => (
                    String::new(),
                    (*name).to_string(),
                    "value".to_string(),
                    None,
                ),
                _ => (
                    String::new(),
                    token.path.clone(),
                    "value".to_string(),
                    None,
                ),
            };

            let scope = match token.scope.clone().or(parsed.3) {
                Some(viewport) => RenderScope::Responsive { viewport },
                None => RenderScope::Static,
            };

            RenderToken {
                group: parsed.0,
                name: parsed.1,
                property: parsed.2,
                value,
                scope,
            }
        })
        .collect()
}

/// Collects responsive viewport names in first-seen order.
pub fn collect_viewports(tokens: &[RenderToken]) -> Vec<String> {
    let mut viewports = Vec::new();
    for token in tokens {
        if let RenderScope::Responsive { viewport } = &token.scope {
            if !viewports.contains(viewport) {
                viewports.push(viewport.clone());
            }
        }
    }
    viewports
}

use artx_domain_tokens::ast::{DimensionValue, TokenType, TokenValue};

pub(super) fn token_type_from_scope(scope: &str) -> Option<TokenType> {
    match scope {
        "OPACITY" => Some(TokenType::Number),
        "CORNER_RADIUS" | "WIDTH_HEIGHT" | "STROKE_FLOAT" | "EFFECT_FLOAT" => {
            Some(TokenType::Dimension)
        }
        _ => None,
    }
}

pub(super) fn domain_type_to_token_type(domain_type: &str) -> Option<TokenType> {
    match domain_type {
        "dimension" | "borderRadius" => Some(TokenType::Dimension),
        _ => None,
    }
}

// Figma FLOAT values carry no unit metadata.
const DEFAULT_DIMENSION_UNIT: &str = "px";

pub(super) fn parse_dimension(raw: &serde_json::Value) -> Option<TokenValue> {
    raw.as_f64().map(|n| {
        TokenValue::Dimension(DimensionValue {
            value: round_figma_value(n),
            unit: DEFAULT_DIMENSION_UNIT.to_string(),
        })
    })
}

pub(super) fn parse_number(raw: &serde_json::Value) -> Option<TokenValue> {
    raw.as_f64()
        .map(|n| TokenValue::Number(round_figma_value(n)))
}

// Remove float32 expansion noise without losing designer-entered precision.
fn round_figma_value(n: f64) -> f64 {
    (n * 10_000.0).round() / 10_000.0
}

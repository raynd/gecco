//! Foundation mappings and value conversion, independent of collections and modes.

mod breakpoints;
mod colors;
mod spacing;
mod typography;

use super::numeric;
use anyhow::{anyhow, Result};
use artx_domain_tokens::ast::{TokenType, TokenValue};

pub(super) fn token_type_from_scope(scope: &str) -> Option<TokenType> {
    typography::token_type_from_scope(scope)
        .or_else(|| spacing::token_type_from_scope(scope))
        .or_else(|| numeric::token_type_from_scope(scope))
}

pub(super) fn domain_type_to_token_type(domain_type: &str) -> Option<TokenType> {
    colors::domain_type_to_token_type(domain_type)
        .or_else(|| spacing::domain_type_to_token_type(domain_type))
        .or_else(|| typography::domain_type_to_token_type(domain_type))
        .or_else(|| breakpoints::domain_type_to_token_type(domain_type))
        .or_else(|| numeric::domain_type_to_token_type(domain_type))
}

pub(super) fn transform_value(
    raw: &serde_json::Value,
    token_type: TokenType,
    variable_name: &str,
) -> Result<TokenValue> {
    match token_type {
        TokenType::Color => colors::parse_color(raw)
            .ok_or_else(|| anyhow!("invalid color value for '{}'", variable_name)),
        TokenType::Dimension => numeric::parse_dimension(raw)
            .ok_or_else(|| anyhow!("invalid numeric value for '{}'", variable_name)),
        TokenType::Number => numeric::parse_number(raw)
            .ok_or_else(|| anyhow!("invalid numeric value for '{}'", variable_name)),
        TokenType::FontFamily => typography::parse_font_family(raw)
            .ok_or_else(|| anyhow!("invalid font family value for '{}'", variable_name)),
        TokenType::FontWeight => typography::parse_font_weight(raw)
            .ok_or_else(|| anyhow!("invalid font weight value for '{}'", variable_name)),
        other => Err(anyhow!(
            "internal error: unexpected mapped token type {:?} for '{}'",
            other,
            variable_name
        )),
    }
}

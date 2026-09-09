use artx_domain_tokens::ast::{FontFamilyValue, FontWeightValue, TokenType, TokenValue};

pub(super) fn token_type_from_scope(scope: &str) -> Option<TokenType> {
    match scope {
        "FONT_FAMILY" => Some(TokenType::FontFamily),
        "FONT_WEIGHT" => Some(TokenType::FontWeight),
        "LINE_HEIGHT" | "LETTER_SPACING" => Some(TokenType::Number),
        "FONT_SIZE" | "PARAGRAPH_SPACING" | "PARAGRAPH_INDENT" => Some(TokenType::Dimension),
        _ => None,
    }
}

pub(super) fn domain_type_to_token_type(domain_type: &str) -> Option<TokenType> {
    match domain_type {
        "fontSize" => Some(TokenType::Dimension),
        // Preserve unitless values: a line-height of 1.5 is a ratio, not 1.5px.
        "lineHeight" | "letterSpacing" => Some(TokenType::Number),
        "fontFamily" => Some(TokenType::FontFamily),
        "fontWeight" => Some(TokenType::FontWeight),
        _ => None,
    }
}

pub(super) fn parse_font_family(raw: &serde_json::Value) -> Option<TokenValue> {
    raw.as_str()
        .map(|s| TokenValue::FontFamily(FontFamilyValue::Single(s.to_string())))
}

pub(super) fn parse_font_weight(raw: &serde_json::Value) -> Option<TokenValue> {
    let numeric = raw.as_f64().and_then(|value| {
        ((0.0..=f64::from(u16::MAX)).contains(&value) && value.fract() == 0.0)
            .then_some(value as u16)
    });

    numeric
        .map(|value| TokenValue::FontWeight(FontWeightValue::Number(value)))
        .or_else(|| {
            raw.as_str()
                .map(|value| TokenValue::FontWeight(FontWeightValue::Named(value.to_string())))
        })
}

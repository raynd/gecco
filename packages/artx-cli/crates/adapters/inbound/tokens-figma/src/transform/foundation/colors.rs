use artx_domain_tokens::ast::{ColorValue, TokenType, TokenValue};

pub(super) fn domain_type_to_token_type(domain_type: &str) -> Option<TokenType> {
    match domain_type {
        "color" => Some(TokenType::Color),
        _ => None,
    }
}

// Render projection needs the computed hex as well as the original components.
pub(super) fn parse_color(raw: &serde_json::Value) -> Option<TokenValue> {
    let obj = raw.as_object()?;
    let r = obj.get("r")?.as_f64()?;
    let g = obj.get("g")?.as_f64()?;
    let b = obj.get("b")?.as_f64()?;
    let a = obj.get("a").and_then(|v| v.as_f64());

    Some(TokenValue::Color(ColorValue::Object {
        color_space: "srgb".to_string(),
        components: [r, g, b],
        alpha: a,
        hex: Some(to_hex(r, g, b, a)),
    }))
}

fn to_hex(r: f64, g: f64, b: f64, a: Option<f64>) -> String {
    let to_byte = |c: f64| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    let (r, g, b) = (to_byte(r), to_byte(g), to_byte(b));

    match a {
        Some(alpha) if alpha < 1.0 => {
            format!("#{:02x}{:02x}{:02x}{:02x}", r, g, b, to_byte(alpha))
        }
        _ => format!("#{:02x}{:02x}{:02x}", r, g, b),
    }
}

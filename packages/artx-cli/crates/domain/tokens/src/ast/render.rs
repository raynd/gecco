//! Rendering projection model.
//!
//! Converts `TokenRegistry` into renderer-oriented tokens used by outbound
//! adapters without relying on legacy `domain::models`.

use serde::{Deserialize, Serialize};

use crate::resolve::format::format_number;

use super::registry::TokenRegistry;
use super::token::{ColorValue, FontFamilyValue, FontWeightValue, TokenType, TokenValue};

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
                    format!(
                        "cubic-bezier({}, {}, {}, {})",
                        c.0[0], c.0[1], c.0[2], c.0[3]
                    )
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
                [group, _name, _property, ..] if token.token_type == TokenType::Color => (
                    (*group).to_string(),
                    parts[1..parts.len() - 1].join("."),
                    parts[parts.len() - 1].to_string(),
                    None,
                ),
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
                // Root color scales use the same name/property pair as grouped scales.
                [name, shade]
                    if token.token_type == TokenType::Color
                        && !shade.is_empty()
                        && shade.bytes().all(|byte| byte.is_ascii_digit()) =>
                {
                    (
                        String::new(),
                        (*name).to_string(),
                        (*shade).to_string(),
                        None,
                    )
                }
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
                _ => (String::new(), token.path.clone(), "value".to_string(), None),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::resolved::ResolvedToken;

    fn make_token(path: &str, token_type: TokenType, value: TokenValue) -> ResolvedToken {
        ResolvedToken {
            path: path.to_string(),
            name: path.split('.').last().unwrap_or("").to_string(),
            token_type,
            value,
            scope: None,
            description: None,
        }
    }

    fn color_token(path: &str, hex: &str) -> ResolvedToken {
        make_token(
            path,
            TokenType::Color,
            TokenValue::Color(ColorValue::Hex(hex.to_string())),
        )
    }

    #[test]
    fn root_color_scales_with_same_shade_remain_distinct() {
        let mut registry = TokenRegistry::new();
        registry.add(color_token("cyan.100", "#cffafe"));
        registry.add(color_token("danger.100", "#fee2e2"));

        let tokens = project_registry_tokens(&registry);

        assert_eq!(tokens.len(), 2);
        for (token, (name, value)) in tokens
            .iter()
            .zip([("cyan", "#cffafe"), ("danger", "#fee2e2")])
        {
            assert_eq!(token.group, "");
            assert_eq!(token.name, name);
            assert_eq!(token.property, "100");
            assert_eq!(token.value, value);
            assert_eq!(token.scope, RenderScope::Static);
        }
    }

    #[test]
    fn root_color_scale_matches_three_part_name_and_property() {
        let mut registry = TokenRegistry::new();
        registry.add(color_token("cyan.100", "#cffafe"));
        registry.add(color_token("colors.cyan.100", "#cffafe"));

        let tokens = project_registry_tokens(&registry);
        let root = &tokens[0];
        let grouped = &tokens[1];

        assert_eq!(root.group, "");
        assert_eq!(grouped.group, "colors");
        assert_eq!(grouped.name, "cyan");
        assert_eq!(grouped.property, "100");
        assert_eq!(root.name, grouped.name);
        assert_eq!(root.property, grouped.property);
        assert_eq!(root.value, grouped.value);
        assert_eq!(root.scope, grouped.scope);
    }

    #[test]
    fn nested_color_groups_are_static_unless_explicitly_scoped() {
        let mut registry = TokenRegistry::new();
        registry.add(color_token("colors.neutral.gray.100", "#f5f5f5"));
        let mut scoped = color_token("colors.neutral.gray.200", "#eeeeee");
        scoped.scope = Some("mobile".into());
        registry.add(scoped);

        let tokens = project_registry_tokens(&registry);
        for token in &tokens {
            assert_eq!(token.group, "colors");
            assert_eq!(token.name, "neutral.gray");
        }
        assert_eq!(tokens[0].property, "100");
        assert_eq!(tokens[0].scope, RenderScope::Static);
        assert_eq!(
            tokens[1].scope,
            RenderScope::Responsive {
                viewport: "mobile".into()
            }
        );
    }

    #[test]
    fn root_color_shades_preserve_ascii_digits_without_parsing() {
        for shade in ["0", "050", "100", "999999999999999999999999999999"] {
            let mut registry = TokenRegistry::new();
            registry.add(color_token(&format!("cyan.{shade}"), "#cffafe"));

            let tokens = project_registry_tokens(&registry);

            assert_eq!(tokens[0].group, "");
            assert_eq!(tokens[0].name, "cyan");
            assert_eq!(tokens[0].property, shade);
        }
    }

    #[test]
    fn named_semantic_and_non_numeric_two_part_colors_are_unchanged() {
        for name in [
            "background",
            "",
            "100a",
            "-100",
            "+100",
            " 100",
            "100 ",
            "１００",
            "١٠٠",
        ] {
            let mut registry = TokenRegistry::new();
            registry.add(color_token(&format!("color.{name}"), "#ffffff"));

            let tokens = project_registry_tokens(&registry);

            assert_eq!(tokens[0].group, "color");
            assert_eq!(tokens[0].name, name);
            assert_eq!(tokens[0].property, "value");
            assert_eq!(tokens[0].scope, RenderScope::Static);
        }
    }

    #[test]
    fn two_part_non_color_tokens_are_unchanged() {
        for name in ["100", "base"] {
            let mut registry = TokenRegistry::new();
            registry.add(make_token(
                &format!("scale.{name}"),
                TokenType::Number,
                TokenValue::Number(100.0),
            ));

            let tokens = project_registry_tokens(&registry);

            assert_eq!(tokens[0].group, "scale");
            assert_eq!(tokens[0].name, name);
            assert_eq!(tokens[0].property, "value");
            assert_eq!(tokens[0].value, "100");
            assert_eq!(tokens[0].scope, RenderScope::Static);
        }
    }

    #[test]
    fn single_segment_colors_are_unchanged() {
        for (name, value) in [("black", "#000000"), ("white", "#ffffff")] {
            let mut registry = TokenRegistry::new();
            registry.add(color_token(name, value));

            let tokens = project_registry_tokens(&registry);

            assert_eq!(tokens[0].group, "");
            assert_eq!(tokens[0].name, name);
            assert_eq!(tokens[0].property, "value");
            assert_eq!(tokens[0].value, value);
            assert_eq!(tokens[0].scope, RenderScope::Static);
        }
    }

    #[test]
    fn root_color_scale_preserves_explicit_responsive_scope() {
        let mut token = color_token("cyan.100", "#cffafe");
        token.scope = Some("desktop".to_string());
        let mut registry = TokenRegistry::new();
        registry.add(token);

        let tokens = project_registry_tokens(&registry);

        assert_eq!(tokens[0].group, "");
        assert_eq!(tokens[0].name, "cyan");
        assert_eq!(tokens[0].property, "100");
        assert_eq!(
            tokens[0].scope,
            RenderScope::Responsive {
                viewport: "desktop".to_string(),
            }
        );
        assert_eq!(collect_viewports(&tokens), vec!["desktop".to_string()]);
    }
}

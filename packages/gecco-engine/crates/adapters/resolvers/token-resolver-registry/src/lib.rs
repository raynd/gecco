//! Registry-backed implementation of the [`TokenResolver`] port.
//!
//! Resolves design-token paths against a domain-tokens [`TokenRegistry`]. This
//! is the explicit cross-context boundary: component specs reference tokens by
//! path, and this adapter answers value lookups without the component domain
//! depending on the token domain.
//!
//! Responsive (viewport-scoped) tokens are resolved to their base value: a
//! static token wins over any viewport variant, and the first (mobile-first)
//! scope is used when only scoped values exist.

use domain_tokens::ast::TokenRegistry;
use port_outbound::{ResolvedTokenValue, TokenResolver};

/// Resolves token paths against an in-memory [`TokenRegistry`].
pub struct RegistryTokenResolver {
    registry: TokenRegistry,
}

impl RegistryTokenResolver {
    pub fn new(registry: TokenRegistry) -> Self {
        Self { registry }
    }

    /// Build a component-domain [`TokenContext`] from the registry.
    pub fn token_context(&self) -> domain_components::TokenContext {
        let mut context = domain_components::TokenContext::default();

        for token in &self.registry.tokens {
            // Static tokens win over viewport-scoped ones; among scoped values,
            // the first (mobile-first) scope wins.
            let is_scoped = token.scope.is_some();
            match context.tokens.get(&token.path) {
                Some(_) if is_scoped => continue, // Keep the earlier (static or mobile-first) value.
                Some(_) => {}                     // A static value replaces an earlier scoped one.
                None => {}
            }

            let value = token_value_to_css(&token.value);
            context.tokens.insert(
                token.path.clone(),
                domain_components::ResolvedToken {
                    path: token.path.clone(),
                    value,
                    token_type: Some(token_type_name(token.token_type)),
                },
            );
        }

        context
    }
}

impl TokenResolver for RegistryTokenResolver {
    fn resolve(&self, path: &str) -> Option<ResolvedTokenValue> {
        let token = self.registry.tokens.iter().find(|t| t.path == path)?;

        // Prefer a static value over viewport-scoped ones.
        let token = self
            .registry
            .tokens
            .iter()
            .find(|t| t.path == path && t.scope.is_none())
            .unwrap_or(token);

        Some(ResolvedTokenValue {
            path: token.path.clone(),
            value: token_value_to_css(&token.value),
            token_type: Some(token_type_name(token.token_type)),
        })
    }

    fn name(&self) -> &'static str {
        "dtcg-registry"
    }
}

/// The kebab-case name of a token type (e.g. `"color"`, `"font-family"`).
fn token_type_name(token_type: domain_tokens::ast::TokenType) -> String {
    match token_type {
        domain_tokens::ast::TokenType::Color => "color".to_string(),
        domain_tokens::ast::TokenType::Dimension => "dimension".to_string(),
        domain_tokens::ast::TokenType::FontFamily => "font-family".to_string(),
        domain_tokens::ast::TokenType::FontWeight => "font-weight".to_string(),
        domain_tokens::ast::TokenType::Duration => "duration".to_string(),
        domain_tokens::ast::TokenType::CubicBezier => "cubic-bezier".to_string(),
        domain_tokens::ast::TokenType::Number => "number".to_string(),
        domain_tokens::ast::TokenType::Typography => "typography".to_string(),
        domain_tokens::ast::TokenType::Shadow => "shadow".to_string(),
        domain_tokens::ast::TokenType::Border => "border".to_string(),
        domain_tokens::ast::TokenType::Transition => "transition".to_string(),
        domain_tokens::ast::TokenType::Gradient => "gradient".to_string(),
        domain_tokens::ast::TokenType::StrokeStyle => "stroke-style".to_string(),
    }
}

/// Convert a typed token value to its CSS string form.
fn token_value_to_css(value: &domain_tokens::ast::TokenValue) -> String {
    match value {
        domain_tokens::ast::TokenValue::String(s) => s.clone(),
        domain_tokens::ast::TokenValue::Number(n) => {
            domain_tokens::resolve::format::format_number(*n)
        }
        domain_tokens::ast::TokenValue::Color(c) => match c {
            domain_tokens::ast::ColorValue::Hex(hex) => hex.to_lowercase(),
            domain_tokens::ast::ColorValue::Object { hex, .. } => {
                hex.clone().map(|h| h.to_lowercase()).unwrap_or_default()
            }
        },
        domain_tokens::ast::TokenValue::Dimension(d) => format!("{}{}", d.value, d.unit),
        domain_tokens::ast::TokenValue::FontFamily(f) => match f {
            domain_tokens::ast::FontFamilyValue::Single(s) => s.clone(),
            domain_tokens::ast::FontFamilyValue::Multiple(items) => items.join(", "),
        },
        domain_tokens::ast::TokenValue::FontWeight(w) => match w {
            domain_tokens::ast::FontWeightValue::Number(n) => n.to_string(),
            domain_tokens::ast::FontWeightValue::Named(s) => s.clone(),
        },
        domain_tokens::ast::TokenValue::Duration(d) => format_duration(d),
        domain_tokens::ast::TokenValue::CubicBezier(c) => {
            format!(
                "cubic-bezier({}, {}, {}, {})",
                c.0[0], c.0[1], c.0[2], c.0[3]
            )
        }
        domain_tokens::ast::TokenValue::Typography(v) => format_typography(v),
        domain_tokens::ast::TokenValue::Shadow(_) => "shadow".to_string(),
        domain_tokens::ast::TokenValue::Border(_) => "border".to_string(),
        domain_tokens::ast::TokenValue::Transition(t) => format_transition(t),
        domain_tokens::ast::TokenValue::Gradient(_) => "gradient".to_string(),
        domain_tokens::ast::TokenValue::StrokeStyle(_) => "stroke-style".to_string(),
    }
}

/// Format a typography value as a CSS typography string.
fn format_typography(_typography: &domain_tokens::ast::TypographyValue) -> String {
    // Typography tokens are complex; for now, output a placeholder that
    // indicates this is a typography token without resolving to the literal
    // string "typography". In a full implementation, this would expand
    // to the resolved font-family, font-size, line-height, etc.
    "typography-token".to_string()
}

/// Format a duration value (e.g. `200ms`, `1.5s`), matching the tokens
/// domain's own duration rendering.
fn format_duration(duration: &domain_tokens::ast::DurationValue) -> String {
    format!("{}{}", duration.value, duration.unit)
}

/// Format a transition value as a CSS transition string (e.g.
/// `200ms 100ms cubic-bezier(0.4, 0, 0.2, 1)`).
fn format_transition(transition: &domain_tokens::ast::TransitionValue) -> String {
    let mut result = format!("{}", format_duration(&transition.duration));
    if let Some(delay) = &transition.delay {
        result.push(' ');
        result.push_str(&format_duration(delay));
    }
    result.push(' ');
    result.push_str(&transition.timing_function);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain_tokens::ast::{ResolvedToken, TokenValue};

    fn registry() -> TokenRegistry {
        let mut registry = TokenRegistry::new();
        registry.add(ResolvedToken {
            path: "colors.action.primary".to_string(),
            name: "primary".to_string(),
            token_type: domain_tokens::ast::TokenType::Color,
            value: TokenValue::Color(domain_tokens::ast::ColorValue::Hex("#007BFF".to_string())),
            scope: None,
            description: None,
        });
        registry.add(ResolvedToken {
            path: "spacing.y.sm".to_string(),
            name: "sm".to_string(),
            token_type: domain_tokens::ast::TokenType::Dimension,
            value: TokenValue::Dimension(domain_tokens::ast::DimensionValue {
                value: 4.0,
                unit: "px".to_string(),
            }),
            scope: None,
            description: None,
        });
        registry
    }

    #[test]
    fn resolves_static_tokens() {
        let resolver = RegistryTokenResolver::new(registry());

        assert_eq!(
            resolver.resolve("colors.action.primary").unwrap().value,
            "#007bff" // lowercased for deterministic output
        );
        assert_eq!(resolver.resolve("spacing.y.sm").unwrap().value, "4px");
        assert!(resolver.resolve("colors.missing").is_none());
    }

    #[test]
    fn static_wins_over_scoped() {
        let mut registry = registry();
        // A viewport-scoped variant of the same path must lose to the static value.
        registry.add(ResolvedToken {
            path: "spacing.y.sm".to_string(),
            name: "sm".to_string(),
            token_type: domain_tokens::ast::TokenType::Dimension,
            value: TokenValue::Dimension(domain_tokens::ast::DimensionValue {
                value: 8.0,
                unit: "px".to_string(),
            }),
            scope: Some("vpl".to_string()),
            description: None,
        });

        let resolver = RegistryTokenResolver::new(registry);
        assert_eq!(resolver.resolve("spacing.y.sm").unwrap().value, "4px");

        let context = resolver.token_context();
        assert_eq!(context.resolve("spacing.y.sm").unwrap(), "4px");
    }

    #[test]
    fn resolve_many_preserves_order() {
        let resolver = RegistryTokenResolver::new(registry());
        let values = resolver.resolve_many(&[
            "spacing.y.sm".to_string(),
            "colors.action.primary".to_string(),
        ]);
        assert_eq!(values.len(), 2);
        assert_eq!(values[0].path, "spacing.y.sm");
    }
}

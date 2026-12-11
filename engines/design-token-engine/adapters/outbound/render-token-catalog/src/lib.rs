//! Versioned, component-oriented token-catalog artifact renderer.
//!
//! Catalog values are CSS-oriented string projections for component binding,
//! not a lossless DTCG interchange format.

use anyhow::Result;
use domain_tokens::ast::{ColorValue, TokenType, TokenValue};
use domain_tokens::{ProcessedTokens, TokenNaming};
use port_outbound::{RenderContext, TokenRenderer};
use std::collections::BTreeMap;
use token_catalog::{CatalogToken, TokenCatalog, SCHEMA, STATIC_SCOPE, VERSION};

#[derive(Default)]
pub struct TokenCatalogRenderer;

impl TokenRenderer for TokenCatalogRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        _naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        let mut catalog = TokenCatalog {
            schema: SCHEMA.to_string(),
            version: VERSION,
            domain: tokens.domain.clone(),
            viewports: context.viewports.clone(),
            tokens: BTreeMap::new(),
        };

        for token in &tokens.registry.tokens {
            let entry = catalog
                .tokens
                .entry(token.path.clone())
                .or_insert_with(|| CatalogToken {
                    token_type: token_type_name(token.token_type).to_string(),
                    values: BTreeMap::new(),
                });
            let scope = token.scope.as_deref().unwrap_or(STATIC_SCOPE);
            entry
                .values
                .insert(scope.to_string(), value_string(&token.value));
        }

        serde_json::to_string_pretty(&catalog)
            .map(|mut json| {
                json.push('\n');
                json
            })
            .map_err(Into::into)
    }

    fn extension(&self) -> &str {
        "token-catalog.json"
    }

    fn output_subdir(&self) -> &str {
        "catalog"
    }
}

fn token_type_name(token_type: TokenType) -> &'static str {
    match token_type {
        TokenType::Color => "color",
        TokenType::Dimension => "dimension",
        TokenType::FontFamily => "font-family",
        TokenType::FontWeight => "font-weight",
        TokenType::Duration => "duration",
        TokenType::CubicBezier => "cubic-bezier",
        TokenType::Number => "number",
        TokenType::Typography => "typography",
        TokenType::Shadow => "shadow",
        TokenType::Border => "border",
        TokenType::Transition => "transition",
        TokenType::Gradient => "gradient",
        TokenType::StrokeStyle => "stroke-style",
    }
}

fn value_string(value: &TokenValue) -> String {
    match value {
        TokenValue::String(value) => value.clone(),
        TokenValue::Number(value) => domain_tokens::resolve::format::format_number(*value),
        TokenValue::Color(ColorValue::Hex(value)) => value.to_lowercase(),
        TokenValue::Color(ColorValue::Object { hex, .. }) => {
            hex.clone().unwrap_or_default().to_lowercase()
        }
        TokenValue::Dimension(value) => format!("{}{}", value.value, value.unit),
        TokenValue::FontFamily(value) => match value {
            domain_tokens::ast::FontFamilyValue::Single(name) => name.clone(),
            domain_tokens::ast::FontFamilyValue::Multiple(names) => names.join(", "),
        },
        TokenValue::FontWeight(value) => match value {
            domain_tokens::ast::FontWeightValue::Number(value) => value.to_string(),
            domain_tokens::ast::FontWeightValue::Named(value) => value.clone(),
        },
        TokenValue::Duration(value) => format!("{}{}", value.value, value.unit),
        TokenValue::CubicBezier(value) => format!(
            "cubic-bezier({}, {}, {}, {})",
            value.0[0], value.0[1], value.0[2], value.0[3]
        ),
        TokenValue::Typography(_) => "typography-token".to_string(),
        TokenValue::Shadow(_) => "shadow".to_string(),
        TokenValue::Border(_) => "border".to_string(),
        TokenValue::Transition(value) => format_transition(value),
        TokenValue::Gradient(_) => "gradient".to_string(),
        TokenValue::StrokeStyle(_) => "stroke-style".to_string(),
    }
}

fn format_transition(value: &domain_tokens::ast::TransitionValue) -> String {
    let mut result = format_duration(&value.duration);
    if let Some(delay) = &value.delay {
        result.push(' ');
        result.push_str(&format_duration(delay));
    }
    result.push(' ');
    result.push_str(&value.timing_function);
    result
}

fn format_duration(value: &domain_tokens::ast::DurationValue) -> String {
    format!("{}{}", value.value, value.unit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain_tokens::ast::{DurationValue, ResolvedToken, TokenRegistry, TransitionValue};
    use std::collections::HashMap;

    #[test]
    fn renders_a_versioned_catalog_with_token_paths_and_viewports() {
        let mut registry = TokenRegistry::new();
        registry.add(ResolvedToken {
            path: "colors.action.primary".to_string(),
            name: "primary".to_string(),
            token_type: TokenType::Color,
            value: TokenValue::Color(ColorValue::Hex("#007BFF".to_string())),
            scope: None,
            description: None,
        });
        registry.add(ResolvedToken {
            path: "colors.action.primary".to_string(),
            name: "primary".to_string(),
            token_type: TokenType::Color,
            value: TokenValue::Color(ColorValue::Hex("#0055CC".to_string())),
            scope: Some("vpm".to_string()),
            description: None,
        });
        let tokens = ProcessedTokens::new("colors", registry);
        let context = RenderContext {
            prefix: "ds".to_string(),
            subject: "color".to_string(),
            viewports: vec!["vps".to_string(), "vpm".to_string()],
            viewport_widths: HashMap::new(),
        };
        let json = TokenCatalogRenderer
            .render(&tokens, &TokenNaming::default(), &context)
            .unwrap();
        let catalog: TokenCatalog = serde_json::from_str(&json).unwrap();
        assert_eq!(catalog.schema, SCHEMA);
        assert_eq!(catalog.viewports, ["vps", "vpm"]);
        assert_eq!(
            catalog.tokens["colors.action.primary"].values[STATIC_SCOPE],
            "#007bff"
        );
        assert_eq!(
            catalog.tokens["colors.action.primary"].values["vpm"],
            "#0055cc"
        );
    }

    #[test]
    fn renders_transition_tokens_as_css_values() {
        let mut registry = TokenRegistry::new();
        registry.add(ResolvedToken {
            path: "motion.transition.fast".to_string(),
            name: "fast".to_string(),
            token_type: TokenType::Transition,
            value: TokenValue::Transition(TransitionValue {
                duration: DurationValue {
                    value: 120.0,
                    unit: "ms".to_string(),
                },
                delay: None,
                timing_function: "ease-in-out".to_string(),
            }),
            scope: None,
            description: None,
        });
        let tokens = ProcessedTokens::new("motion", registry);
        let context = RenderContext {
            prefix: "ds".to_string(),
            subject: "motion".to_string(),
            viewports: Vec::new(),
            viewport_widths: HashMap::new(),
        };

        let json = TokenCatalogRenderer
            .render(&tokens, &TokenNaming::default(), &context)
            .unwrap();
        let catalog: TokenCatalog = serde_json::from_str(&json).unwrap();
        assert_eq!(
            catalog.tokens["motion.transition.fast"].values[STATIC_SCOPE],
            "120ms ease-in-out"
        );
    }
}

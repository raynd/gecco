use std::collections::{HashMap, HashSet};

use anyhow::{bail, Result};

use crate::ast::{project_registry_tokens, RenderScope, TokenRegistry, TokenType, TokenValue};

/// Project-wide responsive ranges, ordered by their minimum width.
#[derive(Debug, Clone, Default)]
pub struct ViewportContract {
    names: Vec<String>,
    min_widths: HashMap<String, String>,
}

impl ViewportContract {
    /// The caller resolves aliases and expressions before constructing the contract.
    pub fn from_registry(registry: &TokenRegistry) -> Result<Self> {
        let mut stops = Vec::new();
        let mut names = HashSet::new();
        for token in &registry.tokens {
            let Some(name) = token.path.strip_prefix("viewport.") else {
                bail!(
                    "Viewport contract token '{}' must use viewport.<name>",
                    token.path
                );
            };
            if name.is_empty()
                || !name.starts_with(|c: char| c.is_ascii_lowercase())
                || !name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            {
                bail!("Viewport name '{name}' must be a lowercase identifier (letters, digits and hyphens)");
            }
            if token.scope.is_some() {
                bail!("Viewport contract token '{}' must be static", token.path);
            }
            if !names.insert(name) {
                bail!("Duplicate viewport '{name}'");
            }
            let TokenValue::Dimension(width) = &token.value else {
                bail!("Viewport '{name}' must be a dimension in px");
            };
            if token.token_type != TokenType::Dimension
                || width.unit != "px"
                || !width.value.is_finite()
                || width.value < 0.0
            {
                bail!("Viewport '{name}' must be a finite, non-negative dimension in px");
            }
            stops.push((name.to_string(), width.value));
        }
        stops.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        if stops.first().map(|(_, width)| *width) != Some(0.0) {
            bail!("Viewport contract requires a base viewport at 0px");
        }
        for pair in stops.windows(2) {
            if pair[0].1 == pair[1].1 {
                bail!(
                    "Viewports '{}' and '{}' have the same minimum width",
                    pair[0].0,
                    pair[1].0
                );
            }
        }
        Ok(Self {
            names: stops.iter().map(|(name, _)| name.clone()).collect(),
            min_widths: stops
                .into_iter()
                .map(|(name, width)| (name, format!("{width}px")))
                .collect(),
        })
    }

    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn min_widths(&self) -> &HashMap<String, String> {
        &self.min_widths
    }

    pub fn validate_tokens(&self, registry: &TokenRegistry) -> Result<()> {
        for (original, token) in registry
            .tokens
            .iter()
            .zip(project_registry_tokens(registry))
        {
            if let RenderScope::Responsive { viewport } = &token.scope {
                if !self.min_widths.contains_key(viewport) {
                    bail!(
                        "Token '{}' references unknown viewport '{viewport}'; declare it in domains.viewports using viewport.<name> tokens",
                        original.path
                    );
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{DimensionValue, ResolvedToken};

    fn registry(stops: &[(&str, f64)]) -> TokenRegistry {
        let mut registry = TokenRegistry::new();
        for (name, width) in stops {
            registry.tokens.push(ResolvedToken {
                path: format!("viewport.{name}"),
                name: name.to_string(),
                token_type: TokenType::Dimension,
                value: TokenValue::Dimension(DimensionValue {
                    value: *width,
                    unit: "px".into(),
                }),
                scope: None,
                description: None,
            });
        }
        registry
    }

    #[test]
    fn orders_by_width_not_names_or_source_order() {
        let contract = ViewportContract::from_registry(&registry(&[
            ("tablet", 768.0),
            ("mobile", 0.0),
            ("desktop", 1200.0),
        ]))
        .unwrap();
        assert_eq!(contract.names(), ["mobile", "tablet", "desktop"]);
        assert_eq!(contract.min_widths()["tablet"], "768px");
    }

    #[test]
    fn rejects_invalid_contracts() {
        for stops in [
            vec![],
            vec![("mobile", 375.0)],
            vec![("mobile", 0.0), ("tablet", 0.0)],
            vec![("mobile", 0.0), ("mobile", 768.0)],
            vec![("Mobile", 0.0)],
            vec![("mobile.nested", 0.0)],
            vec![("mobile", 0.0), ("tablet", -1.0)],
            vec![("mobile", 0.0), ("tablet", f64::NAN)],
        ] {
            assert!(
                ViewportContract::from_registry(&registry(&stops)).is_err(),
                "{stops:?}"
            );
        }
        let mut invalid = registry(&[("mobile", 0.0)]);
        invalid.tokens[0].value = TokenValue::Number(0.0);
        assert!(ViewportContract::from_registry(&invalid).is_err());
        invalid.tokens[0].value = TokenValue::Dimension(DimensionValue {
            value: 0.0,
            unit: "rem".into(),
        });
        assert!(ViewportContract::from_registry(&invalid).is_err());
        invalid.tokens[0].value = TokenValue::Dimension(DimensionValue {
            value: 0.0,
            unit: "px".into(),
        });
        invalid.tokens[0].scope = Some("mobile".into());
        assert!(ViewportContract::from_registry(&invalid).is_err());
    }

    #[test]
    fn static_tokens_need_no_contract_but_responsive_tokens_must_match() {
        let mut tokens = registry(&[("mobile", 0.0)]);
        ViewportContract::default()
            .validate_tokens(&tokens)
            .unwrap();
        tokens.tokens[0].scope = Some("tablet".into());
        assert!(ViewportContract::default()
            .validate_tokens(&tokens)
            .is_err());
        let contract =
            ViewportContract::from_registry(&registry(&[("mobile", 0.0), ("tablet", 768.0)]))
                .unwrap();
        contract.validate_tokens(&tokens).unwrap();
        tokens.tokens[0].scope = Some("Tablet".into());
        assert!(contract.validate_tokens(&tokens).is_err());
    }
}

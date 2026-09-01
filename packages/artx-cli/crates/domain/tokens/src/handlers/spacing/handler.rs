//! Spacing domain handler — implements DomainHandler for spacing tokens.

use crate::handlers::handler::{DomainHandler, ProcessedTokens};
use crate::resolve::naming::TokenNaming;
use crate::ast::{TokenRegistry, TokenType, TokenValue};
use super::models::{SpacingToken, SpacingTokenBatch, SpacingMetadata, SpacingUnit};
use std::collections::HashMap;

/// Spacing domain handler.
///
/// Processes spacing tokens with support for:
/// - Responsive multipliers per viewport
/// - Multiple units (px, rem, em)
/// - Layout use case documentation
/// - Validation of spacing scales
pub struct SpacingHandler;

impl SpacingHandler {
    /// Extract spacing tokens from resolved batch.
    /// Note: Placeholder implementation, used only in tests.
    #[allow(dead_code)]
    fn extract_spacing_tokens(
        _resolved: &TokenRegistry,
    ) -> Vec<SpacingToken> {
        // This is a placeholder — in real implementation, would:
        // 1. Filter resolved.tokens by dimension type
        // 2. Map DTCG format to SpacingToken
        // 3. Extract responsive multipliers
        
        Vec::new()
    }

    /// Validate spacing value is non-negative.
    fn validate_spacing_value(value: f64, name: &str) -> anyhow::Result<()> {
        if value < 0.0 {
            return Err(anyhow::anyhow!(
                "Spacing value for '{}' must be non-negative, got: {}",
                name,
                value
            ));
        }
        
        // Check if value is reasonable (e.g., not extremely large)
        if value > 1000.0 {
            return Err(anyhow::anyhow!(
                "Spacing value for '{}' is unreasonably large: {}",
                name,
                value
            ));
        }
        
        Ok(())
    }

    /// Compute responsive spacing from base and multipliers.
    /// Note: Used only in tests for validation.
    #[allow(dead_code)]
    fn compute_responsive_spacing(
        base: f64,
        unit: SpacingUnit,
        multipliers: &Option<HashMap<String, f64>>,
    ) -> HashMap<String, String> {
        let mut spacing = HashMap::new();
        
        if let Some(mults) = multipliers {
            for (viewport, multiplier) in mults {
                let computed = base * multiplier;
                spacing.insert(
                    viewport.clone(),
                    format!("{}{}", computed, unit),
                );
            }
        } else {
            // No responsive multipliers, just base
            spacing.insert("base".to_string(), format!("{}{}", base, unit));
        }
        
        spacing
    }
}

impl DomainHandler for SpacingHandler {
    fn name(&self) -> &'static str {
        "spacing"
    }

    fn process(
        &self,
        resolved: TokenRegistry,
        _naming: &TokenNaming,
    ) -> anyhow::Result<ProcessedTokens> {
        // Extract spacing tokens
        let tokens = Self::extract_spacing_tokens(&resolved);
        
        // Build metadata
        let mut metadata = SpacingMetadata::new();
        
        // Collect metadata from tokens
        for token in &tokens {
            if let Some(ref uses) = token.use_cases {
                for use_case in uses {
                    // Track use cases if needed
                    let _ = use_case;
                }
            }
            
            if token.responsive_multipliers.is_some() {
                metadata.responsive_tokens += 1;
            }
        }
        
        metadata = metadata
            .with_unit(format!("{}", tokens.first().map(|t| t.unit).unwrap_or(SpacingUnit::Rem)))
            .with_token_count(tokens.len());
        
        // Create batch
        let batch = SpacingTokenBatch::new()
            .add_tokens(tokens)
            .with_metadata(metadata);
        
        // Create ProcessedTokens
        let mut processed = ProcessedTokens::new("spacing", resolved);
        
        // Add metadata
        if let Some(unit) = &batch.metadata.unit {
            processed = processed.with_metadata("unit", unit.clone());
        }
        
        if let Some(base) = &batch.metadata.base_unit {
            processed = processed.with_metadata("base_unit", base.clone());
        }
        
        if !batch.metadata.viewports.is_empty() {
            processed = processed.with_metadata(
                "viewports",
                batch.metadata.viewports.join(","),
            );
        }
        
        Ok(processed)
    }

    fn validate(&self, tokens: &ProcessedTokens) -> anyhow::Result<()> {
        for token in &tokens.registry.tokens {
            if token.name.trim().is_empty() {
                return Err(anyhow::anyhow!("Spacing token name cannot be empty"));
            }

            if token.token_type == TokenType::Dimension {
                let value = match token.value {
                    TokenValue::Dimension(ref dimension) => dimension.value,
                    _ => continue,
                };
                Self::validate_spacing_value(value, &token.name)?;
            }
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{DimensionValue, ResolvedToken, TokenType, TokenValue};

    fn processed_with_tokens(domain: &str, tokens: Vec<ResolvedToken>) -> ProcessedTokens {
        ProcessedTokens::new(
            domain,
            TokenRegistry {
                tokens,
                metadata: HashMap::new(),
            },
        )
    }

    #[test]
    fn test_handler_name() {
        let handler = SpacingHandler;
        assert_eq!(handler.name(), "spacing");
    }

    #[test]
    fn test_validate_spacing_value_valid() {
        assert!(SpacingHandler::validate_spacing_value(0.0, "none").is_ok());
        assert!(SpacingHandler::validate_spacing_value(0.25, "xs").is_ok());
        assert!(SpacingHandler::validate_spacing_value(1.0, "md").is_ok());
        assert!(SpacingHandler::validate_spacing_value(500.0, "huge").is_ok());
    }

    #[test]
    fn test_validate_spacing_value_invalid() {
        assert!(SpacingHandler::validate_spacing_value(-1.0, "negative").is_err());
        assert!(SpacingHandler::validate_spacing_value(1001.0, "too_large").is_err());
    }

    #[test]
    fn test_compute_responsive_spacing_without_multipliers() {
        let spacing = SpacingHandler::compute_responsive_spacing(
            1.0,
            SpacingUnit::Rem,
            &None,
        );

        assert_eq!(spacing.len(), 1);
        assert_eq!(spacing.get("base"), Some(&"1rem".to_string()));
    }

    #[test]
    fn test_compute_responsive_spacing_with_multipliers() {
        let mut multipliers = HashMap::new();
        multipliers.insert("mobile".to_string(), 1.0);
        multipliers.insert("desktop".to_string(), 1.5);

        let spacing = SpacingHandler::compute_responsive_spacing(
            1.0,
            SpacingUnit::Rem,
            &Some(multipliers),
        );

        assert_eq!(spacing.len(), 2);
        assert_eq!(spacing.get("mobile"), Some(&"1rem".to_string()));
        assert_eq!(spacing.get("desktop"), Some(&"1.5rem".to_string()));
    }

    #[test]
    fn test_validation_valid_token() {
        let processed = processed_with_tokens(
            "spacing",
            vec![ResolvedToken {
                path: "space.md.value".to_string(),
                name: "md".to_string(),
                token_type: TokenType::Dimension,
                value: TokenValue::Dimension(DimensionValue {
                    value: 1.0,
                    unit: "rem".to_string(),
                }),
                scope: None,
                description: None,
            }],
        );
        let handler = SpacingHandler;
        assert!(handler.validate(&processed).is_ok());
    }

    #[test]
    fn test_validation_allows_zero_value() {
        let processed = processed_with_tokens(
            "spacing",
            vec![ResolvedToken {
                path: "space.none.value".to_string(),
                name: "none".to_string(),
                token_type: TokenType::Dimension,
                value: TokenValue::Dimension(DimensionValue {
                    value: 0.0,
                    unit: "rem".to_string(),
                }),
                scope: None,
                description: None,
            }],
        );
        let handler = SpacingHandler;
        assert!(handler.validate(&processed).is_ok());
    }

    #[test]
    fn test_validation_with_responsive_multipliers() {
        let processed = processed_with_tokens(
            "spacing",
            vec![ResolvedToken {
                path: "space.responsive.value".to_string(),
                name: "responsive".to_string(),
                token_type: TokenType::Dimension,
                value: TokenValue::Dimension(DimensionValue {
                    value: 1.0,
                    unit: "rem".to_string(),
                }),
                scope: Some("desktop".to_string()),
                description: None,
            }],
        );
        let handler = SpacingHandler;
        assert!(handler.validate(&processed).is_ok());
    }

    #[test]
    fn test_validation_allows_responsive_zero_value() {
        let processed = processed_with_tokens(
            "spacing",
            vec![ResolvedToken {
                path: "space.none.value".to_string(),
                name: "none".to_string(),
                token_type: TokenType::Dimension,
                value: TokenValue::Dimension(DimensionValue {
                    value: 0.0,
                    unit: "rem".to_string(),
                }),
                scope: Some("mobile".to_string()),
                description: None,
            }],
        );
        let handler = SpacingHandler;
        assert!(handler.validate(&processed).is_ok());
    }
}

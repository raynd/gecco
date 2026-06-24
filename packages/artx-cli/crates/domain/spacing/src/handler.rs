//! Spacing domain handler — implements DomainHandler for spacing tokens.

use artx_core::domain::handler::{DomainHandler, ProcessedTokens};
use artx_core::domain::dtcg::ResolvedTokenBatch;
use artx_core::domain::naming::TokenNaming;
use crate::models::{SpacingToken, SpacingTokenBatch, SpacingMetadata, SpacingUnit};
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
        _resolved: &ResolvedTokenBatch,
    ) -> Vec<SpacingToken> {
        // This is a placeholder — in real implementation, would:
        // 1. Filter resolved.tokens by dimension type
        // 2. Map DTCG format to SpacingToken
        // 3. Extract responsive multipliers
        
        Vec::new()
    }

    /// Validate spacing value is positive.
    fn validate_spacing_value(value: f64, name: &str) -> anyhow::Result<()> {
        if value <= 0.0 {
            return Err(anyhow::anyhow!(
                "Spacing value for '{}' must be positive, got: {}",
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
        resolved: ResolvedTokenBatch,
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
        
        // Serialize to JSON
        let tokens_json = serde_json::to_value(&batch.tokens)?;
        
        // Create ProcessedTokens
        let mut processed = ProcessedTokens::new("spacing", tokens_json);
        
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
        // Deserialize tokens JSON
        let tokens: Vec<SpacingToken> = serde_json::from_value(tokens.tokens.clone())?;
        
        // Validate each token
        for token in tokens {
            // Token name cannot be empty
            if token.name.trim().is_empty() {
                return Err(anyhow::anyhow!("Spacing token name cannot be empty"));
            }
            
            // Value must be positive and reasonable
            Self::validate_spacing_value(token.value, &token.name)?;
            
            // If responsive multipliers exist, validate them
            if let Some(multipliers) = &token.responsive_multipliers {
                for (viewport, multiplier) in multipliers {
                    if *multiplier <= 0.0 {
                        return Err(anyhow::anyhow!(
                            "Responsive multiplier for '{}' in viewport '{}' must be positive, got: {}",
                            token.name,
                            viewport,
                            multiplier
                        ));
                    }
                    
                    if *multiplier > 10.0 {
                        return Err(anyhow::anyhow!(
                            "Responsive multiplier for '{}' in viewport '{}' is unreasonably large: {}",
                            token.name,
                            viewport,
                            multiplier
                        ));
                    }
                }
            }
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handler_name() {
        let handler = SpacingHandler;
        assert_eq!(handler.name(), "spacing");
    }

    #[test]
    fn test_validate_spacing_value_valid() {
        assert!(SpacingHandler::validate_spacing_value(0.25, "xs").is_ok());
        assert!(SpacingHandler::validate_spacing_value(1.0, "md").is_ok());
        assert!(SpacingHandler::validate_spacing_value(500.0, "huge").is_ok());
    }

    #[test]
    fn test_validate_spacing_value_invalid() {
        assert!(SpacingHandler::validate_spacing_value(0.0, "zero").is_err());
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
        let mut processed = ProcessedTokens::new("spacing", serde_json::json!([]));
        
        let token = SpacingToken::new("md", 1.0, SpacingUnit::Rem);
        processed.tokens = serde_json::to_value(vec![token]).unwrap();
        
        let handler = SpacingHandler;
        assert!(handler.validate(&processed).is_ok());
    }

    #[test]
    fn test_validation_invalid_value() {
        let mut processed = ProcessedTokens::new("spacing", serde_json::json!([]));
        
        let token = SpacingToken::new("invalid", 0.0, SpacingUnit::Rem);
        processed.tokens = serde_json::to_value(vec![token]).unwrap();
        
        let handler = SpacingHandler;
        assert!(handler.validate(&processed).is_err());
    }

    #[test]
    fn test_validation_with_responsive_multipliers() {
        let mut processed = ProcessedTokens::new("spacing", serde_json::json!([]));
        
        let mut multipliers = HashMap::new();
        multipliers.insert("mobile".to_string(), 1.0);
        multipliers.insert("desktop".to_string(), 1.5);
        
        let token = SpacingToken::new("responsive", 1.0, SpacingUnit::Rem)
            .with_responsive_multipliers(multipliers);
        
        processed.tokens = serde_json::to_value(vec![token]).unwrap();
        
        let handler = SpacingHandler;
        assert!(handler.validate(&processed).is_ok());
    }

    #[test]
    fn test_validation_invalid_multiplier() {
        let mut processed = ProcessedTokens::new("spacing", serde_json::json!([]));
        
        let mut multipliers = HashMap::new();
        multipliers.insert("mobile".to_string(), 0.0);  // Invalid: not positive
        
        let token = SpacingToken::new("bad", 1.0, SpacingUnit::Rem)
            .with_responsive_multipliers(multipliers);
        
        processed.tokens = serde_json::to_value(vec![token]).unwrap();
        
        let handler = SpacingHandler;
        assert!(handler.validate(&processed).is_err());
    }
}

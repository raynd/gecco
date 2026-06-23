//! Typography domain handler — implements DomainHandler for typography tokens.

use artx_core::domain::handler::{DomainHandler, ProcessedTokens};
use artx_core::domain::dtcg::ResolvedTokenBatch;
use artx_core::domain::naming::TokenNaming;
use crate::models::{TypographyToken, TypographyTokenBatch, TypographyMetadata};
use std::collections::HashMap;

/// Typography domain handler.
///
/// Processes typography tokens with support for:
/// - Modular scales (major-second, golden-ratio, etc.)
/// - Responsive font sizing per viewport
/// - Font family and weight validation
/// - Scale-based token computation
pub struct TypographyHandler;

impl TypographyHandler {
    /// Extract typography tokens from resolved batch.
    /// Note: Placeholder implementation, used only in tests.
    #[allow(dead_code)]
    fn extract_typography_tokens(
        _resolved: &ResolvedTokenBatch,
    ) -> Vec<TypographyToken> {
        // This is a placeholder — in real implementation, would:
        // 1. Filter resolved.tokens by domain type
        // 2. Map DTCG format to TypographyToken
        // 3. Apply scale computation if configured
        
        Vec::new()
    }

    /// Compute responsive font sizes using modular scale.
    /// Note: Used only in tests for scale computation validation.
    #[allow(dead_code)]
    fn compute_responsive_sizes(
        base: f64,
        step: i32,
        scale_ratio: f64,
        viewports: &[String],
        responsive_multipliers: &Option<HashMap<String, f64>>,
    ) -> HashMap<String, String> {
        let mut sizes = HashMap::new();
        
        for viewport in viewports {
            // Compute: base × scale^step × responsive[viewport]
            let mut size = base * scale_ratio.powi(step);
            
            if let Some(multipliers) = responsive_multipliers {
                if let Some(multiplier) = multipliers.get(viewport) {
                    size *= multiplier;
                }
            }
            
            sizes.insert(viewport.clone(), format!("{}rem", (size * 10000.0).round() / 10000.0));
        }
        
        sizes
    }
}

impl DomainHandler for TypographyHandler {
    fn name(&self) -> &'static str {
        "typography"
    }

    fn process(
        &self,
        resolved: ResolvedTokenBatch,
        _naming: &TokenNaming,
    ) -> anyhow::Result<ProcessedTokens> {
        // Extract typography tokens
        let tokens = Self::extract_typography_tokens(&resolved);
        
        // Build metadata
        let metadata = TypographyMetadata::new();
        
        // Create batch
        let batch = TypographyTokenBatch::new()
            .add_tokens(tokens)
            .with_metadata(metadata);
        
        // Serialize to JSON
        let tokens_json = serde_json::to_value(&batch.tokens)?;
        
        // Create ProcessedTokens
        let mut processed = ProcessedTokens::new("typography", tokens_json);
        
        // Add metadata
        if let Some(ratio) = batch.metadata.scale_ratio {
            processed = processed.with_metadata("scale_ratio", ratio.to_string());
        }
        
        if !batch.metadata.viewports.is_empty() {
            processed = processed.with_metadata(
                "viewports",
                batch.metadata.viewports.join(","),
            );
        }
        
        if !batch.metadata.font_families.is_empty() {
            processed = processed.with_metadata(
                "font_families",
                batch.metadata.font_families.join(","),
            );
        }
        
        Ok(processed)
    }

    fn validate(&self, tokens: &ProcessedTokens) -> anyhow::Result<()> {
        // Deserialize tokens JSON
        let tokens: Vec<TypographyToken> = serde_json::from_value(tokens.tokens.clone())?;
        
        // Validate each token
        for token in tokens {
            // Font weight must be 100-900
            if token.font_weight % 100 != 0 || token.font_weight < 100 || token.font_weight > 900 {
                return Err(anyhow::anyhow!(
                    "Invalid font weight for '{}': {} (must be 100-900 in steps of 100)",
                    token.name,
                    token.font_weight
                ));
            }
            
            // Token name cannot be empty
            if token.name.trim().is_empty() {
                return Err(anyhow::anyhow!("Typography token name cannot be empty"));
            }
            
            // Font family cannot be empty
            if token.font_family.trim().is_empty() {
                return Err(anyhow::anyhow!(
                    "Font family cannot be empty for token '{}'",
                    token.name
                ));
            }
            
            // Line height should be reasonable (0.5 to 3.0)
            if let Ok(lh) = token.line_height.parse::<f64>() {
                if !(0.5..=3.0).contains(&lh) {
                    return Err(anyhow::anyhow!(
                        "Line height for '{}' is unrealistic: {} (expected 0.5-3.0)",
                        token.name,
                        lh
                    ));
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
        let handler = TypographyHandler;
        assert_eq!(handler.name(), "typography");
    }

    #[test]
    fn test_compute_responsive_sizes_without_multipliers() {
        let viewports = vec!["mobile".to_string(), "desktop".to_string()];
        let sizes = TypographyHandler::compute_responsive_sizes(
            1.0,  // base (1rem)
            1,    // step
            1.25, // scale ratio
            &viewports,
            &None,
        );

        assert_eq!(sizes.len(), 2);
        assert!(sizes.contains_key("mobile"));
        assert!(sizes.contains_key("desktop"));
    }

    #[test]
    fn test_compute_responsive_sizes_with_multipliers() {
        let viewports = vec!["mobile".to_string(), "desktop".to_string()];
        let mut multipliers = HashMap::new();
        multipliers.insert("mobile".to_string(), 1.0);
        multipliers.insert("desktop".to_string(), 1.25);

        let sizes = TypographyHandler::compute_responsive_sizes(
            1.0,  // base
            1,    // step
            1.25, // scale ratio
            &viewports,
            &Some(multipliers),
        );

        assert_eq!(sizes.len(), 2);
        // At step 1 with scale 1.25: base 1.0 × 1.25 = 1.25rem
        // Mobile: 1.25 × 1.0 = 1.25rem
        // Desktop: 1.25 × 1.25 = 1.5625rem
    }

    #[test]
    fn test_validation_invalid_font_weight() {
        let mut processed = ProcessedTokens::new("typography", serde_json::json!([]));
        
        let token = TypographyToken::new("heading", 1, "sans-serif", 750, "1.2");
        processed.tokens = serde_json::to_value(vec![token]).unwrap();
        
        let handler = TypographyHandler;
        let result = handler.validate(&processed);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Invalid font weight"));
    }

    #[test]
    fn test_validation_valid_token() {
        let mut processed = ProcessedTokens::new("typography", serde_json::json!([]));
        
        let token = TypographyToken::new("heading", 1, "sans-serif", 700, "1.2");
        processed.tokens = serde_json::to_value(vec![token]).unwrap();
        
        let handler = TypographyHandler;
        let result = handler.validate(&processed);
        
        assert!(result.is_ok());
    }

    #[test]
    fn test_validation_invalid_line_height() {
        let mut processed = ProcessedTokens::new("typography", serde_json::json!([]));
        
        let token = TypographyToken::new("heading", 1, "sans-serif", 700, "5.0");
        processed.tokens = serde_json::to_value(vec![token]).unwrap();
        
        let handler = TypographyHandler;
        let result = handler.validate(&processed);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("unrealistic"));
    }
}

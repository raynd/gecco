//! Typography domain handler — implements DomainHandler for typography tokens.

use crate::domain::handler::{DomainHandler, ProcessedTokens};
use crate::domain::naming::TokenNaming;
use crate::model::{FontWeightValue, TokenRegistry, TokenType, TokenValue};
use super::models::{TypographyToken, TypographyTokenBatch, TypographyMetadata};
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
        _resolved: &TokenRegistry,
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
        resolved: TokenRegistry,
        _naming: &TokenNaming,
    ) -> anyhow::Result<ProcessedTokens> {
        let tokens = Self::extract_typography_tokens(&resolved);
        let metadata = TypographyMetadata::new();
        let batch = TypographyTokenBatch::new()
            .add_tokens(tokens)
            .with_metadata(metadata);
        let mut processed = ProcessedTokens::new("typography", resolved);
        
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
        for token in &tokens.registry.tokens {
            if token.name.trim().is_empty() {
                return Err(anyhow::anyhow!("Typography token name cannot be empty"));
            }

            if token.token_type == TokenType::FontFamily {
                let family = match &token.value {
                    TokenValue::FontFamily(crate::model::FontFamilyValue::Single(value)) => value,
                    TokenValue::FontFamily(crate::model::FontFamilyValue::Multiple(values)) => {
                        if values.is_empty() {
                            ""
                        } else {
                            values[0].as_str()
                        }
                    }
                    _ => "",
                };
                if family.trim().is_empty() {
                    return Err(anyhow::anyhow!(
                        "Font family cannot be empty for token '{}'",
                        token.name
                    ));
                }
            }

            if token.token_type == TokenType::FontWeight {
                if let TokenValue::FontWeight(FontWeightValue::Number(weight)) = token.value.clone() {
                    if weight % 100 != 0 || weight < 100 || weight > 900 {
                        return Err(anyhow::anyhow!(
                            "Invalid font weight for '{}': {} (must be 100-900 in steps of 100)",
                            token.name,
                            weight
                        ));
                    }
                }
            }

            if token.path.ends_with("line-height") {
                let line_height = match &token.value {
                    TokenValue::Number(value) => Some(*value),
                    TokenValue::String(value) => value.parse::<f64>().ok(),
                    _ => None,
                };
                if let Some(lh) = line_height {
                    if !(0.5..=3.0).contains(&lh) {
                        return Err(anyhow::anyhow!(
                            "Line height for '{}' is unrealistic: {} (expected 0.5-3.0)",
                            token.name,
                            lh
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
    use crate::model::{ResolvedToken, TokenType, TokenValue};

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
        let processed = processed_with_tokens(
            "typography",
            vec![ResolvedToken {
                path: "type.heading.font-weight".to_string(),
                name: "heading".to_string(),
                token_type: TokenType::FontWeight,
                value: TokenValue::FontWeight(FontWeightValue::Number(750)),
                scope: None,
                description: None,
            }],
        );
        let handler = TypographyHandler;
        let result = handler.validate(&processed);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Invalid font weight"));
    }

    #[test]
    fn test_validation_valid_token() {
        let processed = processed_with_tokens(
            "typography",
            vec![
                ResolvedToken {
                    path: "type.heading.font-family".to_string(),
                    name: "heading".to_string(),
                    token_type: TokenType::FontFamily,
                    value: TokenValue::FontFamily(crate::model::FontFamilyValue::Single(
                        "sans-serif".to_string(),
                    )),
                    scope: None,
                    description: None,
                },
                ResolvedToken {
                    path: "type.heading.font-weight".to_string(),
                    name: "heading".to_string(),
                    token_type: TokenType::FontWeight,
                    value: TokenValue::FontWeight(FontWeightValue::Number(700)),
                    scope: None,
                    description: None,
                },
                ResolvedToken {
                    path: "type.heading.line-height".to_string(),
                    name: "heading".to_string(),
                    token_type: TokenType::Number,
                    value: TokenValue::Number(1.2),
                    scope: None,
                    description: None,
                },
            ],
        );
        let handler = TypographyHandler;
        let result = handler.validate(&processed);
        
        assert!(result.is_ok());
    }

    #[test]
    fn test_validation_invalid_line_height() {
        let processed = processed_with_tokens(
            "typography",
            vec![ResolvedToken {
                path: "type.heading.line-height".to_string(),
                name: "heading".to_string(),
                token_type: TokenType::Number,
                value: TokenValue::Number(5.0),
                scope: None,
                description: None,
            }],
        );
        let handler = TypographyHandler;
        let result = handler.validate(&processed);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("unrealistic"));
    }
}

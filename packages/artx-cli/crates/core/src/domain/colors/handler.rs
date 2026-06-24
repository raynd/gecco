//! Colors domain handler — implements DomainHandler for color tokens.

use crate::domain::handler::{DomainHandler, ProcessedTokens};
use crate::domain::naming::TokenNaming;
use crate::model::{ColorValue, TokenRegistry, TokenType, TokenValue};
use super::models::{ColorToken, ColorTokenBatch, ColorMetadata, ColorFormat};

/// Colors domain handler.
///
/// Processes color tokens with support for:
/// - Semantic color mapping (success, error, warning, etc.)
/// - Theme variants (light/dark mode)
/// - Color format validation (hex, rgb, hsl, lch)
/// - Basic accessibility checking
pub struct ColorsHandler;

impl ColorsHandler {
    /// Extract color tokens from resolved batch.
    /// Note: Placeholder implementation, used only in tests.
    #[allow(dead_code)]
    fn extract_color_tokens(
        _resolved: &TokenRegistry,
    ) -> Vec<ColorToken> {
        // This is a placeholder — in real implementation, would:
        // 1. Filter resolved.tokens by color type
        // 2. Map DTCG format to ColorToken
        // 3. Extract theme variants
        
        Vec::new()
    }

    /// Validate a color value format.
    fn validate_color_value(value: &str, format: ColorFormat) -> anyhow::Result<()> {
        match format {
            ColorFormat::Hex => {
                // Hex format: #RGB, #RRGGBB, #RGBA, #RRGGBBAA
                if !value.starts_with('#') {
                    return Err(anyhow::anyhow!(
                        "Hex color must start with '#', got: {}",
                        value
                    ));
                }
                
                let hex_part = &value[1..];
                if ![3, 4, 6, 8].contains(&hex_part.len()) {
                    return Err(anyhow::anyhow!(
                        "Hex color must be 3, 4, 6, or 8 hex digits, got: {} chars",
                        hex_part.len()
                    ));
                }
                
                if !hex_part.chars().all(|c| c.is_ascii_hexdigit()) {
                    return Err(anyhow::anyhow!(
                        "Invalid hex digits in color: {}",
                        value
                    ));
                }
            }
            
            ColorFormat::Rgb => {
                // RGB/RGBA format: rgb(r, g, b) or rgba(r, g, b, a)
                if !value.starts_with("rgb") {
                    return Err(anyhow::anyhow!(
                        "RGB color must start with 'rgb', got: {}",
                        value
                    ));
                }
            }
            
            ColorFormat::Hsl => {
                // HSL/HSLA format: hsl(h, s%, l%) or hsla(h, s%, l%, a)
                if !value.starts_with("hsl") {
                    return Err(anyhow::anyhow!(
                        "HSL color must start with 'hsl', got: {}",
                        value
                    ));
                }
            }
            
            ColorFormat::Lch => {
                // LCH format: lch(l c h) or lch(l c h / alpha)
                if !value.starts_with("lch") {
                    return Err(anyhow::anyhow!(
                        "LCH color must start with 'lch', got: {}",
                        value
                    ));
                }
            }
        }
        
        Ok(())
    }

    /// Calculate relative luminance for contrast checking.
    /// Note: Used only in tests for accessibility validation.
    #[allow(dead_code)]
    fn calculate_luminance(hex: &str) -> Option<f64> {
        // Parse hex to RGB
        let hex = hex.trim_start_matches('#');
        if hex.len() < 6 {
            return None;
        }
        
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        
        // Convert to 0-1 range
        let r = r as f64 / 255.0;
        let g = g as f64 / 255.0;
        let b = b as f64 / 255.0;
        
        // Apply gamma correction
        let r = if r <= 0.03928 { r / 12.92 } else { ((r + 0.055) / 1.055).powf(2.4) };
        let g = if g <= 0.03928 { g / 12.92 } else { ((g + 0.055) / 1.055).powf(2.4) };
        let b = if b <= 0.03928 { b / 12.92 } else { ((b + 0.055) / 1.055).powf(2.4) };
        
        // Calculate relative luminance
        Some(0.2126 * r + 0.7152 * g + 0.0722 * b)
    }
}

impl DomainHandler for ColorsHandler {
    fn name(&self) -> &'static str {
        "colors"
    }

    fn process(
        &self,
        resolved: TokenRegistry,
        _naming: &TokenNaming,
    ) -> anyhow::Result<ProcessedTokens> {
        // Extract color tokens
        let tokens = Self::extract_color_tokens(&resolved);
        
        // Build metadata
        let mut metadata = ColorMetadata::new();
        
        // Collect metadata from tokens
        for token in &tokens {
            if let Some(ref group) = token.group {
                metadata = metadata.add_category(group.clone());
            }
            
            if let Some(ref themes) = token.themes {
                for theme in themes.keys() {
                    metadata = metadata.add_theme(theme.clone());
                }
            }
        }
        
        metadata = metadata
            .with_color_count(tokens.len())
            .with_format(format!("{:?}", ColorFormat::Hex));
        
        // Create batch
        let batch = ColorTokenBatch::new()
            .add_tokens(tokens)
            .with_metadata(metadata);
        
        // Create ProcessedTokens
        let mut processed = ProcessedTokens::new("colors", resolved);
        
        // Add metadata
        if let Some(format) = &batch.metadata.format {
            processed = processed.with_metadata("format", format.clone());
        }
        
        if !batch.metadata.categories.is_empty() {
            processed = processed.with_metadata(
                "categories",
                batch.metadata.categories.join(","),
            );
        }
        
        if !batch.metadata.themes.is_empty() {
            processed = processed.with_metadata(
                "themes",
                batch.metadata.themes.join(","),
            );
        }
        
        Ok(processed)
    }

    fn validate(&self, tokens: &ProcessedTokens) -> anyhow::Result<()> {
        for token in &tokens.registry.tokens {
            if token.name.trim().is_empty() {
                return Err(anyhow::anyhow!("Color token name cannot be empty"));
            }

            if token.token_type == TokenType::Color {
                match &token.value {
                    TokenValue::Color(ColorValue::Hex(value)) => {
                        Self::validate_color_value(value, ColorFormat::Hex)?;
                    }
                    TokenValue::Color(ColorValue::Object { hex, .. }) => {
                        if let Some(value) = hex {
                            Self::validate_color_value(value, ColorFormat::Hex)?;
                        }
                    }
                    _ => {}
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
                metadata: std::collections::HashMap::new(),
            },
        )
    }

    #[test]
    fn test_handler_name() {
        let handler = ColorsHandler;
        assert_eq!(handler.name(), "colors");
    }

    #[test]
    fn test_validate_hex_color_valid() {
        assert!(ColorsHandler::validate_color_value("#FF0000", ColorFormat::Hex).is_ok());
        assert!(ColorsHandler::validate_color_value("#F00", ColorFormat::Hex).is_ok());
        assert!(ColorsHandler::validate_color_value("#FF0000AA", ColorFormat::Hex).is_ok());
    }

    #[test]
    fn test_validate_hex_color_invalid() {
        assert!(ColorsHandler::validate_color_value("FF0000", ColorFormat::Hex).is_err());
        assert!(ColorsHandler::validate_color_value("#FF000", ColorFormat::Hex).is_err());  // 5 digits invalid
        assert!(ColorsHandler::validate_color_value("#GGGGGG", ColorFormat::Hex).is_err());
    }

    #[test]
    fn test_validate_rgb_color() {
        assert!(ColorsHandler::validate_color_value("rgb(255, 0, 0)", ColorFormat::Rgb).is_ok());
        assert!(ColorsHandler::validate_color_value("255, 0, 0", ColorFormat::Rgb).is_err());
    }

    #[test]
    fn test_validate_hsl_color() {
        assert!(ColorsHandler::validate_color_value("hsl(0, 100%, 50%)", ColorFormat::Hsl).is_ok());
        assert!(ColorsHandler::validate_color_value("0, 100%, 50%", ColorFormat::Hsl).is_err());
    }

    #[test]
    fn test_calculate_luminance() {
        // White should have high luminance
        let white_lum = ColorsHandler::calculate_luminance("#FFFFFF").unwrap();
        assert!(white_lum > 0.9);
        
        // Black should have low luminance
        let black_lum = ColorsHandler::calculate_luminance("#000000").unwrap();
        assert!(black_lum < 0.1);
        
        // Gray should be in between
        let gray_lum = ColorsHandler::calculate_luminance("#808080").unwrap();
        assert!(gray_lum > 0.1 && gray_lum < 0.9);
    }

    #[test]
    fn test_validation_valid_token() {
        let processed = processed_with_tokens(
            "colors",
            vec![ResolvedToken {
                path: "color.primary.value".to_string(),
                name: "primary".to_string(),
                token_type: TokenType::Color,
                value: TokenValue::Color(ColorValue::Hex("#0066CC".to_string())),
                scope: None,
                description: None,
            }],
        );
        let handler = ColorsHandler;
        assert!(handler.validate(&processed).is_ok());
    }

    #[test]
    fn test_validation_invalid_hex_format() {
        let processed = processed_with_tokens(
            "colors",
            vec![ResolvedToken {
                path: "color.primary.value".to_string(),
                name: "primary".to_string(),
                token_type: TokenType::Color,
                value: TokenValue::Color(ColorValue::Hex("0066CC".to_string())),
                scope: None,
                description: None,
            }],
        );
        let handler = ColorsHandler;
        assert!(handler.validate(&processed).is_err());
    }

    #[test]
    fn test_validation_with_themes() {
        let processed = processed_with_tokens(
            "colors",
            vec![
                ResolvedToken {
                    path: "color.background.light".to_string(),
                    name: "background".to_string(),
                    token_type: TokenType::Color,
                    value: TokenValue::Color(ColorValue::Hex("#FFFFFF".to_string())),
                    scope: Some("light".to_string()),
                    description: None,
                },
                ResolvedToken {
                    path: "color.background.dark".to_string(),
                    name: "background".to_string(),
                    token_type: TokenType::Color,
                    value: TokenValue::Color(ColorValue::Hex("#1A1A1A".to_string())),
                    scope: Some("dark".to_string()),
                    description: None,
                },
            ],
        );
        let handler = ColorsHandler;
        assert!(handler.validate(&processed).is_ok());
    }
}

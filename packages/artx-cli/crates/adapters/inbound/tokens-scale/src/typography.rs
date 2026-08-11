//! Typography-specific token generation.
//!
//! High-level API for generating typography tokens with sensible defaults.

use anyhow::Result;
use artx_domain_tokens::ast::DimensionValue;
use artx_domain_tokens::TokenRegistry;
use std::collections::HashMap;

use crate::scale::{ScaleConfig, ScaleGenerator};

/// Typography-specific generator with preset configurations.
pub struct TypographyGenerator;

impl TypographyGenerator {
    /// Generate typography tokens using a modular scale preset.
    ///
    /// # Arguments
    ///
    /// * `preset` - Scale preset name: "major-third", "golden-ratio", etc.
    /// * `base_size` - Base font size (e.g., 1.0 rem, 16 px)
    /// * `viewports` - Ordered list of viewport names
    /// * `responsive_multipliers` - Viewport-specific multipliers
    pub fn from_preset(
        preset: &str,
        base_size: DimensionValue,
        viewports: Vec<String>,
        responsive_multipliers: HashMap<String, f64>,
    ) -> Result<TokenRegistry> {
        let ratio = Self::preset_ratio(preset)?;

        // Default typography steps (Changed to floats!)
        let mut steps = HashMap::new();
        steps.insert("caption".to_string(), -2.0);
        steps.insert("small".to_string(), -1.0);
        steps.insert("body".to_string(), 0.0);
        steps.insert("subheading".to_string(), 1.0);
        steps.insert("heading-3".to_string(), 2.0);
        steps.insert("heading-2".to_string(), 3.0);
        steps.insert("heading-1".to_string(), 4.0);
        Self::validate_steps(&steps)?;

        let config = ScaleConfig {
            ratio,
            base: base_size,
            steps,
            font_family: None,
            font_weights: None,
            line_heights: None,
            viewports: if viewports.is_empty() {
                None
            } else {
                Some(viewports)
            },
            responsive: if responsive_multipliers.is_empty() {
                None
            } else {
                Some(responsive_multipliers)
            },
            breakpoints: None,
            step_responsive: None,
        };

        let generator = ScaleGenerator::new(config);
        generator.generate()
    }

    /// Get the ratio for a preset scale name.
    pub fn preset_ratio(preset: &str) -> Result<f64> {
        match preset {
            "minor-second" => Ok(1.067),
            "major-second" => Ok(1.125),
            "minor-third" => Ok(1.200),
            "major-third" => Ok(1.250),
            "perfect-fourth" => Ok(1.333),
            "augmented-fourth" => Ok(1.414),
            "perfect-fifth" => Ok(1.500),
            "golden-ratio" => Ok(1.618),
            _ => Err(anyhow::anyhow!("Unknown scale preset: {}", preset)),
        }
    }

    fn validate_steps(steps: &HashMap<String, f64>) -> Result<()> {
        if steps.len() < 8 {
            return Err(anyhow::anyhow!(
                "Typography scale must define at least 8 steps; found {}",
                steps.len()
            ));
        }

        Ok(())
    }

    /// Available preset names.
    pub fn available_presets() -> Vec<&'static str> {
        vec![
            "minor-second",
            "major-second",
            "minor-third",
            "major-third",
            "perfect-fourth",
            "augmented-fourth",
            "perfect-fifth",
            "golden-ratio",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preset_ratio_major_third() {
        assert_eq!(
            TypographyGenerator::preset_ratio("major-third").unwrap(),
            1.250
        );
    }

    #[test]
    fn test_all_preset_ratios() {
        for preset in TypographyGenerator::available_presets() {
            assert!(TypographyGenerator::preset_ratio(preset).is_ok());
        }
    }

    #[test]
    fn test_generate_from_preset() {
        let config = ScaleConfig {
            ratio: 1.250,
            base: DimensionValue {
                value: 1.0,
                unit: "rem".to_string(),
            },
            // Changed these test inputs to floats as well!
            steps: [("body".to_string(), 0.0), ("heading-1".to_string(), 4.0)]
                .iter()
                .cloned()
                .collect(),
            font_family: None,
            font_weights: None,
            line_heights: None,
            viewports: None,
            responsive: None,
            breakpoints: None,
            step_responsive: None,
        };

        let gen = ScaleGenerator::new(config);
        let batch = gen.generate().unwrap();
        assert!(!batch.tokens.is_empty());
    }
}

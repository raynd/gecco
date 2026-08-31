//! Scale-based token generation.
//!
//! Computes concrete typography token values using the formula:
//! `fontSize = base × ratio^step × responsive_multiplier`

use anyhow::Result;
use artx_domain_tokens::ast::{
    DimensionValue, FontFamilyValue, FontWeightValue, ResolvedToken, TokenRegistry, TokenType,
    TokenValue,
};
use std::collections::HashMap;

/// Configuration for scale-based token generation.
#[derive(Debug, Clone)]
pub struct ScaleConfig {
    /// Scale ratio (e.g., 1.250 for major-third)
    pub ratio: f64,

    /// Base font size at step 0
    pub base: DimensionValue,

    /// Named steps to generate: name → step number
    /// e.g., { "body": 0, "heading-1": 4, "caption": -2 }
    pub steps: HashMap<String, f64>,

    /// Font family for all generated types (optional)
    pub font_family: Option<FontFamilyValue>,

    /// Font weight per step (optional, defaults to 400 for all)
    pub font_weights: Option<HashMap<String, FontWeightValue>>,

    /// Line heights per step (optional, defaults to 1.5 for all)
    pub line_heights: Option<HashMap<String, f64>>,

    /// Viewport names (ordered smallest first for mobile-first cascade)
    pub viewports: Option<Vec<String>>,

    /// Responsive multipliers per viewport
    pub responsive: Option<HashMap<String, f64>>,

    /// Breakpoint values per viewport
    pub breakpoints: Option<HashMap<String, String>>,

    /// Per-step responsive overrides (e.g., headings scale more than body)
    /// e.g., { "heading-1": { "sm": 1.0, "md": 1.2 } }
    pub step_responsive: Option<HashMap<String, HashMap<String, f64>>>,
}

impl Default for ScaleConfig {
    fn default() -> Self {
        Self {
            ratio: 1.250,
            base: DimensionValue {
                value: 1.0,
                unit: "rem".to_string(),
            },
            steps: HashMap::new(),
            font_family: None,
            font_weights: None,
            line_heights: None,
            viewports: None,
            responsive: None,
            breakpoints: None,
            step_responsive: None,
        }
    }
}

/// Scale-based token generator.
pub struct ScaleGenerator {
    config: ScaleConfig,
}

impl ScaleGenerator {
    /// Create a new scale generator.
    pub fn new(config: ScaleConfig) -> Self {
        Self { config }
    }

    /// Generate typography tokens from the scale configuration.
    pub fn generate(&self) -> Result<TokenRegistry> {
        let mut tokens = Vec::new();
        let viewports = self.config.viewports.clone().unwrap_or_default();
        let responsive = self.config.responsive.clone().unwrap_or_default();

        // Steps live in a `HashMap`, whose iteration order is random per
        // process; the generated file is written in token order, so sort the
        // step names to keep every artifact (generated file, CSS, manifest)
        // byte-stable across runs.
        let mut step_names: Vec<&String> = self.config.steps.keys().collect();
        step_names.sort();

        for step_name in step_names {
            let step_num = self
                .config
                .steps
                .get(step_name)
                .expect("key just collected");
            // Get font size for this step at base viewport (no multiplier)
            let base_size = self.compute_font_size(*step_num);

            // Get font weight
            let font_weight = self
                .config
                .font_weights
                .as_ref()
                .and_then(|weights| weights.get(step_name))
                .cloned()
                .unwrap_or(FontWeightValue::Number(400));

            // Get line height
            let line_height = self
                .config
                .line_heights
                .as_ref()
                .and_then(|heights| heights.get(step_name))
                .copied()
                .unwrap_or(1.5);

            // Generate one token per viewport if responsive config exists
            if !viewports.is_empty() {
                for viewport in &viewports {
                    // Get responsive multiplier for this viewport
                    let multiplier = self
                        .config
                        .step_responsive
                        .as_ref()
                        .and_then(|sr| sr.get(step_name))
                        .and_then(|m| m.get(viewport))
                        .or_else(|| responsive.get(viewport))
                        .copied()
                        .unwrap_or(1.0);

                    let responsive_size = DimensionValue {
                        value: ((base_size.value * multiplier) * 1000.0).round() / 1000.0,
                        unit: base_size.unit.clone(),
                    };

                    tokens.extend(self.create_tokens(
                        step_name,
                        &responsive_size,
                        font_weight.clone(),
                        line_height,
                        Some(viewport.clone()),
                    ));
                }
            } else {
                // No viewports — single static token
                tokens.extend(self.create_tokens(
                    step_name,
                    &base_size,
                    font_weight.clone(),
                    line_height,
                    None,
                ));
            }
        }

        Ok(TokenRegistry {
            tokens,
            metadata: HashMap::new(),
        })
    }

    /// Computes font size for a given step.
    ///
    /// Formula: base × ratio^step
    fn compute_font_size(&self, step: f64) -> DimensionValue {
        let computed = self.config.base.value * self.config.ratio.powf(step);
        let rounded = (computed * 1000.0).round() / 1000.0;

        DimensionValue {
            value: rounded,
            unit: self.config.base.unit.clone(),
        }
    }

    /// Creates resolved tokens for a single step/value combination.
    fn create_tokens(
        &self,
        name: &str,
        font_size: &DimensionValue,
        _font_weight: FontWeightValue,
        line_height: f64,
        viewport: Option<String>,
    ) -> Vec<ResolvedToken> {
        let group = infer_group(name);
        let base_path = if let Some(viewport) = viewport {
            format!("{}.{}.{}", group, name, viewport)
        } else {
            format!("{}.{}", group, name)
        };

        vec![
            ResolvedToken {
                path: format!("{}.font-size", base_path),
                name: "font-size".to_string(),
                token_type: TokenType::Dimension,
                value: TokenValue::Dimension(font_size.clone()),
                scope: None,
                description: None,
            },
            ResolvedToken {
                path: format!("{}.line-height", base_path),
                name: "line-height".to_string(),
                token_type: TokenType::Number,
                value: TokenValue::Number(line_height),
                scope: None,
                description: None,
            },
        ]
    }
}

fn infer_group(name: &str) -> String {
    for prefix in ["display", "heading", "body", "small", "caption", "code"] {
        if name.starts_with(prefix) {
            return prefix.to_string();
        }
    }

    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_font_size_major_third() {
        let config = ScaleConfig {
            ratio: 1.250,
            base: DimensionValue {
                value: 1.0,
                unit: "rem".to_string(),
            },
            steps: Default::default(),
            font_family: None,
            font_weights: None,
            line_heights: None,
            viewports: None,
            responsive: None,
            breakpoints: None,
            step_responsive: None,
        };

        let gen = ScaleGenerator::new(config);

        // Step 0 = base (1.0)
        assert_eq!(gen.compute_font_size(0.0).value, 1.0);

        // Step 1 = 1.0 * 1.25 = 1.25
        assert_eq!(gen.compute_font_size(1.0).value, 1.25);

        // Step 2 = 1.0 * 1.25^2 = 1.5625
        assert!((gen.compute_font_size(2.0).value - 1.5625).abs() < 0.001);

        // Step -1 = 1.0 * 1.25^-1 = 0.8
        assert!((gen.compute_font_size(-1.0).value - 0.8).abs() < 0.001);
    }

    #[test]
    fn test_generate_static_tokens() {
        let mut steps = HashMap::new();
        steps.insert("body".to_string(), 0.0);
        steps.insert("heading-1".to_string(), 4.0);

        let config = ScaleConfig {
            ratio: 1.250,
            base: DimensionValue {
                value: 1.0,
                unit: "rem".to_string(),
            },
            steps,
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

        // Should have 4 tokens (2 properties × 2 steps)
        assert_eq!(batch.tokens.len(), 4);
    }

    #[test]
    fn test_generate_responsive_tokens() {
        let mut steps = HashMap::new();
        steps.insert("body".to_string(), 0.0);

        let mut responsive = HashMap::new();
        responsive.insert("sm".to_string(), 1.0);
        responsive.insert("md".to_string(), 1.067);

        let config = ScaleConfig {
            ratio: 1.250,
            base: DimensionValue {
                value: 1.0,
                unit: "rem".to_string(),
            },
            steps,
            font_family: None,
            font_weights: None,
            line_heights: None,
            viewports: Some(vec!["sm".to_string(), "md".to_string()]),
            responsive: Some(responsive),
            breakpoints: None,
            step_responsive: None,
        };

        let gen = ScaleGenerator::new(config);
        let batch = gen.generate().unwrap();

        // Should have 4 tokens (2 properties × 2 viewports)
        assert_eq!(batch.tokens.len(), 4);
    }
}

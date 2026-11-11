//! Token generator for Artx.
//!
//! This crate generates DTCG-compliant token files from scale presets and configuration.
//! It produces concrete token values that are then consumed by the compiler.
//!
//! Key principle: The compiler (artx-core) never sees steps, ratios, or scale names.
//! It only sees resolved DTCG token values.
//!
//! # Example
//!
//! ```ignore
//! use generator::{generate, ScaleConfig};
//! use artx_domain_tokens::ast::DimensionValue;
//!
//! let config = ScaleConfig {
//!     ratio: 1.250,
//!     base: DimensionValue { value: 1.0, unit: "rem".to_string() },
//!     steps: vec![
//!         ("body".to_string(), 0),
//!         ("heading-1".to_string(), 4),
//!     ].into_iter().collect(),
//!     ..Default::default()
//! };
//!
//! let tokens = generate(config)?;
//! ```

pub mod demo;
pub mod preset;
pub mod scale;
pub mod typography;

pub use scale::{ScaleConfig, ScaleGenerator};
pub use typography::TypographyGenerator;

use anyhow::Result;
use artx_domain_tokens::TokenRegistry;
use artx_port_inbound::TokenSource;

/// Generates a token batch from a scale configuration.
pub fn generate(config: ScaleConfig) -> Result<TokenRegistry> {
    let generator = ScaleGenerator::new(config);
    generator.generate()
}

/// Inbound adapter that produces tokens from scale configuration.
pub struct ScaleGeneratorAdapter {
    pub config: ScaleConfig,
}

impl TokenSource for ScaleGeneratorAdapter {
    fn parse(&self, _input: &str) -> Result<TokenRegistry> {
        generate(self.config.clone())
    }

    fn name(&self) -> &'static str {
        "scale-generator"
    }

    fn supported_formats(&self) -> Vec<&'static str> {
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    use artx_domain_tokens::ast::DimensionValue;
    use artx_port_inbound::TokenSource;

    #[test]
    fn test_scale_adapter_metadata() {
        let adapter = ScaleGeneratorAdapter {
            config: ScaleConfig {
                ratio: 1.25,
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
            },
        };
        assert_eq!(adapter.name(), "scale-generator");
        assert!(adapter.supported_formats().is_empty());
    }
}

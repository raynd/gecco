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
//! use artx_generate::{generate, ScaleConfig};
//! use artx_core::domain::dtcg::DimensionValue;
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

pub mod scale;
pub mod typography;

pub use scale::{ScaleGenerator, ScaleConfig};
pub use typography::TypographyGenerator;

use anyhow::Result;
use artx_core::domain::dtcg::ResolvedTokenBatch;

/// Generates a token batch from a scale configuration.
pub fn generate(config: ScaleConfig) -> Result<ResolvedTokenBatch> {
    let generator = ScaleGenerator::new(config);
    generator.generate()
}

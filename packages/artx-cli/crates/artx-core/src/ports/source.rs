//! Source port — inbound adapter contract.
//!
//! Source adapters load design token data from external systems
//! (YAML files, Figma API, Tokens Studio, etc.) and convert it
//! to domain models.
//!
//! # Contract
//!
//! - Adapters own all I/O and format-specific parsing
//! - Must return fully resolved domain models (no unresolved references)
//! - Domain never sees file paths, YAML structures, or API responses

use anyhow::Result;

use crate::domain::models::TypographyInput;

/// Inbound port for loading typography token data.
///
/// Implementations include:
/// - `adapter_yaml::YamlSource` — DTCG-compliant YAML files
/// - (future) `adapter_figma::FigmaSource` — Figma Variables API
/// - (future) `adapter_tokens_studio::TokensStudioSource` — Tokens Studio JSON
///
/// **Note:** This is typography-specific. Future domains (colors, spacing) will have their own sources.
pub trait TypographySource {
    /// Loads typography configuration and returns domain-ready input.
    ///
    /// All references must be resolved and all defaults applied.
    fn load_typography(&self) -> Result<TypographyInput>;

    /// Validates the source configuration without producing output.
    ///
    /// Used by `artx typo validate` to check configuration before building.
    fn validate(&self) -> Result<()>;
}

// Alias for backwards compatibility during migration
pub use TypographySource as TokenSource;

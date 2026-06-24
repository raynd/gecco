//! Inbound source port.
//!
//! `TokenSource` abstracts any input adapter that can produce tokens for the core pipeline.

use anyhow::Result;

use crate::model::TokenRegistry;

/// Inbound port — any source of design tokens.
pub trait TokenSource: Send + Sync {
    /// Parse input payload into a token registry.
    fn parse(&self, input: &str) -> Result<TokenRegistry>;

    /// Human-readable source name (e.g., "dtcg", "scale-generator").
    fn name(&self) -> &'static str;

    /// Supported input formats (e.g., ["json", "yaml"]).
    fn supported_formats(&self) -> Vec<&'static str>;
}

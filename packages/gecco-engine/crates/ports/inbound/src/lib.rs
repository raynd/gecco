//! Inbound source ports.
//!
//! These traits define how data enters the Gecco system from various sources.

use anyhow::Result;
use domain_components::ComponentSpec;
use domain_tokens::TokenRegistry;

/// Inbound port — any source of design tokens.
pub trait TokenSource: Send + Sync {
    /// Parse input payload into a token registry.
    fn parse(&self, input: &str) -> Result<TokenRegistry>;

    /// Human-readable source name (e.g., "dtcg", "scale-generator").
    fn name(&self) -> &'static str;

    /// Supported input formats (e.g., ["json", "yaml"]).
    fn supported_formats(&self) -> Vec<&'static str>;
}

/// Inbound port — any source of UI component specifications.
pub trait ComponentSpecSource: Send + Sync {
    /// Parse an input payload into a canonical component specification.
    fn parse_spec(&self, input: &str) -> Result<ComponentSpec>;

    /// Human-readable source name (e.g. "component-json").
    fn name(&self) -> &'static str;
}

//! Inbound source ports.
//!
//! These traits define how data enters the Artx system from various sources.

use anyhow::Result;
use artx_domain_tokens::TokenRegistry;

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
///
/// Stub for Phase 6: Component Domain implementation.
pub trait ComponentSpecSource: Send + Sync {
    /// Parse input payload into a component specification AST.
    /// (ReturnType to be defined in artx-domain-components)
    fn parse_spec(&self, _input: &str) -> Result<()> {
        Ok(())
    }

    fn name(&self) -> &'static str;
}

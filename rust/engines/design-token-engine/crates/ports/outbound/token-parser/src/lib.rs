//! Outbound contract for parsing a token payload. Retrieval is a separate operation.

use anyhow::Result;
use domain_tokens::TokenRegistry;

/// Converts a supplied payload into domain tokens without selecting or fetching a source.
pub trait TokenSource: Send + Sync {
    /// Parse input payload into a token registry.
    fn parse(&self, input: &str) -> Result<TokenRegistry>;

    /// Human-readable source name (e.g., "dtcg", "figma").
    fn name(&self) -> &'static str;

    /// Supported input formats (e.g., ["json", "yaml"]).
    fn supported_formats(&self) -> Vec<&'static str>;
}

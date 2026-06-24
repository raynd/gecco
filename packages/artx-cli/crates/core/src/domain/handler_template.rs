//! Template for implementing domain handlers.
//!
//! Copy this structure when implementing a new domain handler.
//! Replace "Example" with your domain name and implement the required methods.
//!
//! Example:
//! ```rust,ignore
//! pub struct ShadowsHandler;
//!
//! impl DomainHandler for ShadowsHandler {
//!     fn name(&self) -> &'static str {
//!         "shadows"
//!     }
//!     
//!     fn process(&self, resolved, naming) -> Result<ProcessedTokens> {
//!         // Extract and process shadow tokens
//!     }
//!     
//!     fn validate(&self, tokens) -> Result<()> {
//!         // Validate shadow constraints
//!     }
//! }
//! ```

use super::handler::{DomainHandler, ProcessedTokens};
use crate::domain::dtcg::ResolvedTokenBatch;
use crate::domain::naming::TokenNaming;

/// Example Domain Handler Template
/// 
/// This is a template showing the minimal structure needed to implement
/// a domain handler. Copy and adapt for new domains.
pub struct ExampleDomainHandler;

impl DomainHandler for ExampleDomainHandler {
    fn name(&self) -> &'static str {
        "example"
    }

    fn process(
        &self,
        _resolved: ResolvedTokenBatch,
        _naming: &TokenNaming,
    ) -> anyhow::Result<ProcessedTokens> {
        // Steps to implement:
        // 1. Extract tokens from ResolvedTokenBatch that belong to this domain
        // 2. Filter by domain type or naming pattern
        // 3. Apply domain-specific transformations/computations
        // 4. Build ProcessedTokens with structured output
        //
        // Example:
        // let tokens = resolved.tokens
        //     .iter()
        //     .filter(|t| t.meta.domain == "example")
        //     .map(|t| transform_token(t))
        //     .collect::<Vec<_>>();
        //
        // Ok(ProcessedTokens::new(
        //     "example",
        //     serde_json::to_value(tokens)?
        // ))

        todo!("Implement domain-specific token processing")
    }

    fn validate(&self, _tokens: &ProcessedTokens) -> anyhow::Result<()> {
        // Steps to implement:
        // 1. Extract typed data from tokens.tokens using serde_json deserialization
        // 2. Validate domain-specific constraints:
        //    - Required fields are present
        //    - Values are in valid ranges
        //    - Cross-token relationships are valid
        // 3. Return Err() if validation fails, Ok(()) if passes
        //
        // Example:
        // let data: Vec<ExampleToken> = serde_json::from_value(
        //     tokens.tokens.clone()
        // )?;
        //
        // for token in data {
        //     if token.name.is_empty() {
        //         return Err(anyhow!("Token name cannot be empty"));
        //     }
        // }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_handler_name() {
        let handler = ExampleDomainHandler;
        assert_eq!(handler.name(), "example");
    }
}

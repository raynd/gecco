//! Domain-specific handler trait for extensible architecture.
//!
//! This module defines the contract for domain-specific token processing,
//! enabling future domains (Shadows, Borders, Theming, etc.) while maintaining
//! zero breaking changes to the CLI interface.

use crate::ast::TokenRegistry;
use crate::resolve::naming::TokenNaming;
use std::collections::HashMap;

/// Domain handler contract — all domains must implement this trait.
///
/// Handlers are responsible for domain-specific token processing, validation,
/// and metadata management. They allow the architecture to scale beyond the
/// current generic pipeline.
pub trait DomainHandler: Send + Sync {
    /// Domain name (e.g., "typography", "colors", "spacing")
    fn name(&self) -> &'static str;

    /// Parse and process domain-specific tokens from resolved batch.
    ///
    /// This method receives a resolved token batch and should:
    /// 1. Extract tokens relevant to this domain
    /// 2. Apply domain-specific transformations (scales, responsive multipliers, etc.)
    /// 3. Return ProcessedTokens with domain-specific structure
    fn process(
        &self,
        resolved: TokenRegistry,
        naming: &TokenNaming,
    ) -> anyhow::Result<ProcessedTokens>;

    /// Validate domain-specific constraints.
    ///
    /// This method should validate:
    /// - Required fields are present
    /// - Values are in valid ranges
    /// - Domain-specific constraints are met
    fn validate(&self, tokens: &ProcessedTokens) -> anyhow::Result<()>;
}

/// Output of domain processing — can be domain-specific structure.
///
/// This struct carries typed token data produced by the core pipeline.
#[derive(Debug, Clone)]
pub struct ProcessedTokens {
    /// Domain name (e.g., "typography", "colors")
    pub domain: String,

    /// Typed resolved registry for downstream rendering and reporting.
    pub registry: TokenRegistry,

    /// Metadata (e.g., viewports, scales, responsive multipliers)
    /// Used for code generation and output formatting
    pub metadata: HashMap<String, String>,
}

impl ProcessedTokens {
    /// Create new ProcessedTokens.
    pub fn new(domain: impl Into<String>, registry: TokenRegistry) -> Self {
        Self {
            domain: domain.into(),
            registry,
            metadata: HashMap::new(),
        }
    }

    /// Add metadata to tokens.
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }
}

/// Registry of available domain handlers.
///
/// This registry maintains all registered domain handlers and provides
/// lookup by domain name. It's the central point for handler management
/// in the architecture.
pub struct DomainRegistry {
    handlers: HashMap<String, Box<dyn DomainHandler>>,
}

impl DomainRegistry {
    /// Create a new empty domain registry.
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
        }
    }

    /// Register a domain handler.
    pub fn register(&mut self, handler: Box<dyn DomainHandler>) {
        self.handlers.insert(handler.name().to_string(), handler);
    }

    /// Get a handler by domain name.
    pub fn get(&self, name: &str) -> Option<&dyn DomainHandler> {
        self.handlers.get(name).map(|b| b.as_ref())
    }

    /// List all registered domain names.
    pub fn domains(&self) -> Vec<&str> {
        self.handlers.keys().map(|s| s.as_str()).collect()
    }

    /// Check if a domain is registered.
    pub fn has(&self, name: &str) -> bool {
        self.handlers.contains_key(name)
    }

    /// Get number of registered handlers.
    pub fn len(&self) -> usize {
        self.handlers.len()
    }

    /// Check if registry is empty.
    pub fn is_empty(&self) -> bool {
        self.handlers.is_empty()
    }
}

impl Default for DomainRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockHandler;

    impl DomainHandler for MockHandler {
        fn name(&self) -> &'static str {
            "mock"
        }

        fn process(
            &self,
            resolved: TokenRegistry,
            _naming: &TokenNaming,
        ) -> anyhow::Result<ProcessedTokens> {
            Ok(ProcessedTokens::new("mock", resolved))
        }

        fn validate(&self, _tokens: &ProcessedTokens) -> anyhow::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn test_registry_empty() {
        let registry = DomainRegistry::new();
        assert!(registry.is_empty());
        assert_eq!(registry.len(), 0);
    }

    #[test]
    fn test_registry_register() {
        let mut registry = DomainRegistry::new();
        let handler = Box::new(MockHandler);
        registry.register(handler);

        assert!(!registry.is_empty());
        assert_eq!(registry.len(), 1);
        assert!(registry.has("mock"));
        assert!(registry.get("mock").is_some());
    }

    #[test]
    fn test_registry_get_nonexistent() {
        let registry = DomainRegistry::new();
        assert!(registry.get("nonexistent").is_none());
    }

    #[test]
    fn test_registry_domains() {
        let mut registry = DomainRegistry::new();
        registry.register(Box::new(MockHandler));
        let domains = registry.domains();
        assert_eq!(domains, vec!["mock"]);
    }

    #[test]
    fn test_processed_tokens_new() {
        let tokens = ProcessedTokens::new("typography", TokenRegistry::new());
        assert_eq!(tokens.domain, "typography");
        assert!(tokens.metadata.is_empty());
    }

    #[test]
    fn test_processed_tokens_with_metadata() {
        let tokens = ProcessedTokens::new("typography", TokenRegistry::new())
            .with_metadata("viewports", "mobile,tablet,desktop")
            .with_metadata("scale", "1.25");

        assert_eq!(
            tokens.metadata.get("viewports").unwrap(),
            "mobile,tablet,desktop"
        );
        assert_eq!(tokens.metadata.get("scale").unwrap(), "1.25");
    }
}

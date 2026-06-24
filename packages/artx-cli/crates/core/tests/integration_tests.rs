//! Integration tests for domain handlers.
//!
//! These tests verify that domain handlers work together correctly
//! and integrate with the broader architecture.

#[cfg(test)]
mod integration_tests {
    use artx_core::domain::handler::{DomainHandler, DomainRegistry, ProcessedTokens};

    /// Mock handler for testing.
    struct MockTypographyHandler;

    impl DomainHandler for MockTypographyHandler {
        fn name(&self) -> &'static str {
            "typography"
        }

        fn process(
            &self,
            _resolved: artx_core::domain::dtcg::ResolvedTokenBatch,
            _naming: &artx_core::domain::naming::TokenNaming,
        ) -> anyhow::Result<ProcessedTokens> {
            Ok(ProcessedTokens::new("typography", serde_json::json!({"tokens": []})))
        }

        fn validate(&self, _tokens: &ProcessedTokens) -> anyhow::Result<()> {
            Ok(())
        }
    }

    struct MockColorsHandler;

    impl DomainHandler for MockColorsHandler {
        fn name(&self) -> &'static str {
            "colors"
        }

        fn process(
            &self,
            _resolved: artx_core::domain::dtcg::ResolvedTokenBatch,
            _naming: &artx_core::domain::naming::TokenNaming,
        ) -> anyhow::Result<ProcessedTokens> {
            Ok(ProcessedTokens::new("colors", serde_json::json!({"colors": []})))
        }

        fn validate(&self, _tokens: &ProcessedTokens) -> anyhow::Result<()> {
            Ok(())
        }
    }

    struct MockSpacingHandler;

    impl DomainHandler for MockSpacingHandler {
        fn name(&self) -> &'static str {
            "spacing"
        }

        fn process(
            &self,
            _resolved: artx_core::domain::dtcg::ResolvedTokenBatch,
            _naming: &artx_core::domain::naming::TokenNaming,
        ) -> anyhow::Result<ProcessedTokens> {
            Ok(ProcessedTokens::new("spacing", serde_json::json!({"spacing": []})))
        }

        fn validate(&self, _tokens: &ProcessedTokens) -> anyhow::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn test_multiple_handlers_registration() {
        let mut registry = DomainRegistry::new();
        
        registry.register(Box::new(MockTypographyHandler));
        registry.register(Box::new(MockColorsHandler));
        registry.register(Box::new(MockSpacingHandler));
        
        assert_eq!(registry.len(), 3);
        assert!(registry.has("typography"));
        assert!(registry.has("colors"));
        assert!(registry.has("spacing"));
    }

    #[test]
    fn test_domain_lookup() {
        let mut registry = DomainRegistry::new();
        registry.register(Box::new(MockTypographyHandler));
        registry.register(Box::new(MockColorsHandler));
        
        assert!(registry.get("typography").is_some());
        assert!(registry.get("colors").is_some());
        assert!(registry.get("spacing").is_none());
    }

    #[test]
    fn test_domains_list() {
        let mut registry = DomainRegistry::new();
        registry.register(Box::new(MockTypographyHandler));
        registry.register(Box::new(MockColorsHandler));
        registry.register(Box::new(MockSpacingHandler));
        
        let domains = registry.domains();
        assert_eq!(domains.len(), 3);
        assert!(domains.contains(&"typography"));
        assert!(domains.contains(&"colors"));
        assert!(domains.contains(&"spacing"));
    }

    #[test]
    fn test_handler_name_retrieval() {
        let handler = MockTypographyHandler;
        assert_eq!(handler.name(), "typography");
        
        let handler = MockColorsHandler;
        assert_eq!(handler.name(), "colors");
        
        let handler = MockSpacingHandler;
        assert_eq!(handler.name(), "spacing");
    }

    #[test]
    fn test_no_duplicate_domains() {
        let mut registry = DomainRegistry::new();
        registry.register(Box::new(MockTypographyHandler));
        registry.register(Box::new(MockTypographyHandler));  // Register same domain again
        
        assert_eq!(registry.len(), 1);  // Should only have one
    }
}

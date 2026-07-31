//! Domain handler initialization and management.
//!
//! This module initializes the domain handler registry with all available handlers
//! and provides utilities for handler lookup and processing.

use artx_domain_tokens::handlers::colors::ColorsHandler;
use artx_domain_tokens::handlers::spacing::SpacingHandler;
use artx_domain_tokens::handlers::typography::TypographyHandler;
use artx_domain_tokens::handlers::DomainRegistry;

/// Create and initialize the domain handler registry with all handlers.
pub fn initialize_handlers() -> DomainRegistry {
    let mut registry = DomainRegistry::new();

    // Register all available domain handlers
    registry.register(Box::new(TypographyHandler));
    registry.register(Box::new(ColorsHandler));
    registry.register(Box::new(SpacingHandler));

    registry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initialize_handlers() {
        let registry = initialize_handlers();
        let domains = registry.domains();

        // Verify all three handlers are registered
        assert_eq!(domains.len(), 3);
        assert!(domains.contains(&"typography"));
        assert!(domains.contains(&"colors"));
        assert!(domains.contains(&"spacing"));
    }

    #[test]
    fn test_handler_lookup() {
        let registry = initialize_handlers();

        // Test each handler can be looked up
        assert!(registry.get("typography").is_some());
        assert!(registry.get("colors").is_some());
        assert!(registry.get("spacing").is_some());

        // Test non-existent handler
        assert!(registry.get("unknown").is_none());
    }
}

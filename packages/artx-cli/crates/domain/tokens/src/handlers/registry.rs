//! Handler registry initialization module.
//!
//! This module provides functions for creating and configuring the domain handler registry
//! with all available domain handlers.

use crate::handlers::handler::{DomainHandler, DomainRegistry};

/// Create a fully initialized domain registry with all available handlers.
///
/// This is the primary entry point for handler initialization. It:
/// 1. Creates a new registry
/// 2. Registers all available domain handlers
/// 3. Returns the configured registry ready for use
pub fn create_domain_registry() -> DomainRegistry {
    // Note: Handlers are registered by the CLI module (see artx-cli/src/handlers.rs)
    // This keeps artx-core independent from domain-specific implementations
    DomainRegistry::new()
}

/// Get a specific handler by domain name.
///
/// Returns None if the handler is not registered.
pub fn get_handler<'a>(
    registry: &'a DomainRegistry,
    domain: &str,
) -> Option<&'a dyn DomainHandler> {
    registry.get(domain)
}

/// Check if a domain is supported.
pub fn is_domain_supported(registry: &DomainRegistry, domain: &str) -> bool {
    registry.has(domain)
}

/// Get list of all supported domains.
pub fn list_supported_domains(registry: &DomainRegistry) -> Vec<&str> {
    registry.domains()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_domain_registry() {
        let registry = create_domain_registry();
        assert!(registry.is_empty());
    }

    #[test]
    fn test_list_supported_domains() {
        let registry = create_domain_registry();
        let domains = list_supported_domains(&registry);
        assert!(domains.is_empty());
    }
}

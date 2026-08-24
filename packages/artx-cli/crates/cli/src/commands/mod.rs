//! CLI command implementations.

use anyhow::bail;

use crate::config::{Config, DomainConfig};

pub mod build;
pub mod clean;
pub mod component;
pub mod convert;
pub mod generate;
pub mod init;
pub mod validate;

/// Selects the domains a command should act on.
///
/// With a `filter`, resolves to that single domain (erroring on unknown); with
/// no filter, resolves to all configured domains. Shared by the `build`,
/// `validate`, and `clean` commands so the "unknown domain" / "no domains"
/// handling stays in one place.
pub fn select_domains<'a>(
    config: &'a Config,
    filter: &'a Option<String>,
) -> anyhow::Result<Vec<(&'a String, &'a DomainConfig)>> {
    if let Some(name) = filter {
        match config.domains.get(name) {
            Some(domain) => Ok(vec![(name, domain)]),
            None => {
                let available: Vec<_> = config.domain_names();
                bail!(
                    "Unknown domain '{}'. Available: {}",
                    name,
                    available.join(", ")
                );
            }
        }
    } else {
        Ok(config.domains.iter().collect())
    }
}

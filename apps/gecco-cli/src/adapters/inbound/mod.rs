//! CLI command implementations.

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
/// no filter, resolves to all configured domains. Retained for CLI-library callers;
/// token use cases invoke the same application selection policy directly.
pub fn select_domains<'a>(
    config: &'a Config,
    filter: &'a Option<String>,
) -> anyhow::Result<Vec<(&'a String, &'a DomainConfig)>> {
    let names = application_tokens::ports::inbound::build::select_domain_names(
        config.domains.keys(),
        filter.as_deref(),
    )?;
    Ok(names
        .into_iter()
        .map(|name| {
            (
                name,
                config.domains.get(name).expect("selected domain exists"),
            )
        })
        .collect())
}

//! Source ingest subsystem — turns a domain's `source` into a raw `TokenRegistry`.
//!
//! Handles both ingest variants: a file/resolver source parsed through the
//! `TokenSource` port (with optional override merges), and a Figma source fetched
//! through the Figma adapter. Both produce an unresolved `TokenRegistry` that the
//! orchestrator then resolves and evaluates.

use anyhow::{Context, Result};
use artx_domain_tokens::ast::TokenRegistry;
use artx_port_inbound::TokenSource;

use crate::config::DomainConfig;

/// Ingests a domain's tokens into a raw (unresolved) `TokenRegistry`.
///
/// A Figma source is fetched via the Figma adapter; otherwise the file/resolver
/// source is parsed through the `TokenSource` port and merged with any overrides.
pub(crate) fn ingest(source: &dyn TokenSource, domain: &DomainConfig) -> Result<TokenRegistry> {
    if matches!(domain.source.source_type, crate::config::SourceType::Figma) {
        fetch_figma_registry(domain)
    } else {
        parse_domain_source(source, domain)
    }
}

/// Parses a file/resolver source and merges any configured overrides.
///
/// A DTCG resolver (file/mode-based responsive composition) takes precedence over
/// a plain config file when present.
fn parse_domain_source(source: &dyn TokenSource, domain: &DomainConfig) -> Result<TokenRegistry> {
    // DTCG resolver: file/mode-based responsive composition takes precedence.
    if let Some(resolver_path) = &domain.source.resolver {
        return artx_adapter_tokens_file::resolver::resolve_responsive(
            resolver_path,
            &domain.source.viewport_modifier,
        )
        .with_context(|| format!("Failed to resolve: {}", resolver_path.display()));
    }

    let config_path =
        domain.source.config.as_ref().ok_or_else(|| {
            anyhow::anyhow!("Domain source requires either 'config' or 'resolver'")
        })?;

    let mut merged = artx_adapter_tokens_file::parse_file_with_source(source, config_path)
        .with_context(|| format!("Failed to parse: {}", config_path.display()))?;

    for override_path in &domain.source.overrides {
        let override_registry =
            artx_adapter_tokens_file::parse_file_with_source(source, override_path).with_context(
                || format!("Failed to parse override: {}", override_path.display()),
            )?;
        merged = artx_domain_tokens::merge_override(merged, override_registry);
    }

    Ok(merged)
}

/// Fetches and transforms a Figma-sourced domain's tokens using
/// `source.figma.*` config. Uses `source.figma.mode` (if set) to select a
/// specific theme/mode; otherwise uses each variable's collection default.
fn fetch_figma_registry(domain: &DomainConfig) -> Result<TokenRegistry> {
    let figma = domain.source.figma.as_ref().ok_or_else(|| {
        anyhow::anyhow!("Domain source.type is 'figma' but source.figma config block is missing")
    })?;

    let options = figma.to_source_options();

    artx_adapter_tokens_figma::fetch_and_transform(
        &figma.file_key,
        &figma.pat_env,
        &options,
        figma.mode.as_deref(),
    )
    .with_context(|| {
        format!(
            "Failed to fetch tokens from figma file '{}'",
            figma.file_key
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ingest_selects_file_source_for_non_figma_domain() {
        // A non-Figma domain with no resolver falls back to requiring `config`.
        // We assert the ingest path errors clearly when config is absent rather
        // than reaching into the Figma adapter.
        let domain = crate::config::DomainConfig {
            generate: None,
            source: crate::config::SourceConfig {
                source_type: crate::config::SourceType::File,
                config: None,
                scales: None,
                breakpoints: None,
                overrides: vec![],
                resolver: None,
                viewport_modifier: "viewport".to_string(),
                figma: None,
            },
            output: crate::config::OutputConfig {
                directory: std::path::PathBuf::from("./build"),
                filename: "x".to_string(),
                formats: vec![],
                paths: Default::default(),
            },
            naming: crate::config::NamingConfig {
                static_pattern: None,
                working_pattern: None,
            },
            subject: "x".to_string(),
        };

        let source = crate::container::Container::new().get_tokens_file_source();
        let err = ingest(source.as_ref(), &domain).unwrap_err();
        assert!(
            err.to_string()
                .contains("Domain source requires either 'config' or 'resolver'"),
            "unexpected error: {err}"
        );
    }
}

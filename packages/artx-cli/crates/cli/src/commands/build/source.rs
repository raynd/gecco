//! Source ingest subsystem — turns a domain's `source` into a raw `TokenRegistry`.
//!
//! Handles both ingest variants: a file/resolver source parsed through the
//! `TokenSource` port (with optional override merges), and a Figma source that is
//! fetched through the Figma adapter, **normalized to on-disk DTCG schema files**,
//! and then re-ingested through the file/resolver path. Both produce an unresolved
//! `TokenRegistry` that the orchestrator then resolves and evaluates.

use std::path::Path;

use anyhow::{Context, Result};
use artx_domain_tokens::ast::{collect_viewports, project_registry_tokens, TokenRegistry};
use artx_port_inbound::TokenSource;
use artx_port_outbound::DtcgWriter;

use crate::config::DomainConfig;

/// Ingests a domain's tokens into a raw (unresolved) `TokenRegistry`.
///
/// A Figma source is fetched via the Figma adapter, **normalized to on-disk DTCG
/// schema files**, and then re-ingested through the file/resolver path so it
/// resolves breakpoints exactly like a hand-authored `file` source. A file source
/// is parsed through the `TokenSource` port and merged with overrides.
///
/// `dtcg` is the outbound writer used to materialize the Figma registry; the
/// domain's `source.figma.tokens_dir` is the materialization target.
pub(crate) fn ingest(
    source: &dyn TokenSource,
    domain: &DomainConfig,
    dtcg: &dyn DtcgWriter,
    viewport_order: &[String],
) -> Result<TokenRegistry> {
    if matches!(domain.source.source_type, crate::config::SourceType::Figma) {
        // Phase 1: fetch + normalize from the Figma API.
        let registry = fetch_figma_registry(domain)?;
        // Phase 2 + 3: materialize to DTCG files, then re-ingest through the
        // file/resolver path so breakpoint resolution matches a `file` source.
        materialize_and_reingest(source, domain, dtcg, registry, viewport_order)
    } else {
        parse_domain_source(source, domain, viewport_order)
    }
}

/// Phase 1: fetch + normalize a Figma domain into an in-memory `TokenRegistry`.
///
/// Transport + normalization only — the inbound adapter stays I/O-light. This is
/// the half that needs the network; the materialize + re-ingest half is
/// separate so it can be tested offline against a recorded registry.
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

/// Phases 2 + 3: materialize a Figma registry to DTCG files, then re-ingest.
///
/// The responsive axis is whatever viewports the materialized registry carries
/// (per-viewport override files), so the Figma and file paths share one
/// breakpoint-resolution mechanism (`resolver::resolve_responsive`).
pub(crate) fn materialize_and_reingest(
    source: &dyn TokenSource,
    domain: &DomainConfig,
    dtcg: &dyn DtcgWriter,
    registry: TokenRegistry,
    viewport_order: &[String],
) -> Result<TokenRegistry> {
    let tokens_dir = domain
        .source
        .figma
        .as_ref()
        .map(|f| f.tokens_dir.clone())
        .ok_or_else(|| anyhow::anyhow!("Figma domain is missing source.figma.tokens_dir"))?;

    // 2. Materialize to DTCG schema files named after the domain's output
    //    filename (shaped like a hand-authored token set: `<name>.vp-0-base.json`
    //    + per-viewport overrides + `<name>.resolver.json`). The per-viewport
    //    override files are ordered by the breakpoint contract (mobile-first)
    //    so they line up with the `@media` output; only viewports that actually
    //    carry tokens are emitted, and any uncontracted ones keep their registry
    //    (appearance) order at the end.
    let name = materialized_name(domain);
    let mut viewports = collect_viewports(&project_registry_tokens(&registry));
    order_viewports_by_contract(&mut viewports, viewport_order);
    dtcg.write_responsive(&tokens_dir, name, &registry, &viewports)
        .with_context(|| format!("Failed to materialize DTCG schema files for figma domain"))?;

    // 3. Re-ingest through the file/resolver path (contract-ordered cascade).
    reingest_from_dir(source, domain, &tokens_dir, name, viewport_order)
}

/// The file-name prefix the DTCG materializer uses for a domain's emitted files.
///
/// Derived from `domain.output.filename` (the same prefix the rendered outputs
/// use) so a materialized domain's DTCG set lines up with its artifacts; an
/// empty filename falls back to `tokens`.
fn materialized_name(domain: &DomainConfig) -> &str {
    if domain.output.filename.is_empty() {
        "tokens"
    } else {
        &domain.output.filename
    }
}

/// Phase 3: re-ingest a materialized Figma domain from the emitted DTCG files.
///
/// A static registry yields a single `<name>.vp-0-base.json`; a responsive
/// registry additionally yields a `<name>.resolver.json` that composes the
/// per-viewport override files. Both are read through the same DTCG resolver /
/// file path a hand-authored `file` source uses, so breakpoint resolution is
/// identical.
fn reingest_from_dir(
    source: &dyn TokenSource,
    domain: &DomainConfig,
    dir: &Path,
    name: &str,
    viewport_order: &[String],
) -> Result<TokenRegistry> {
    // Responsive: the resolver document is the new source. The breakpoint-derived
    // viewport order (plumbed through `ingest`) drives the mobile-first cascade.
    let resolver_path = dir.join(artx_adapter_render_dtcg::resolver_file_name(name));
    if resolver_path.exists() {
        return artx_adapter_tokens_file::resolver::resolve_responsive(
            &resolver_path,
            &domain.source.viewport_modifier,
            viewport_order,
        )
        .with_context(|| format!("Failed to resolve: {}", resolver_path.display()));
    }

    // Static: the base file is the new source.
    let base_path = dir.join(artx_adapter_render_dtcg::base_file_name(name));
    artx_adapter_tokens_file::parse_file_with_source(source, &base_path).with_context(|| {
        format!(
            "Failed to parse materialized base file {}",
            base_path.display()
        )
    })
}

/// Parses a file/resolver source and merges any configured overrides.
///
/// A DTCG resolver (file/mode-based responsive composition) takes precedence over
/// a plain config file when present.
fn parse_domain_source(
    source: &dyn TokenSource,
    domain: &DomainConfig,
    viewport_order: &[String],
) -> Result<TokenRegistry> {
    // DTCG resolver: file/mode-based responsive composition takes precedence.
    // The breakpoint-derived viewport order (plumbed through `ingest`) drives the
    // mobile-first cascade.
    if let Some(resolver_path) = &domain.source.resolver {
        return artx_adapter_tokens_file::resolver::resolve_responsive(
            resolver_path,
            &domain.source.viewport_modifier,
            viewport_order,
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

/// Reorders a registry's viewports (in token-appearance order) to follow the
/// breakpoint contract's mobile-first `contract_order`. Viewports absent from
/// the contract keep their relative appearance order at the end, so the
/// materialized override files — and the resolver composing them — are ordered
/// exactly like the `@media` output. An empty contract is a no-op (legacy
/// appearance order), matching `resolve_responsive`'s empty-order semantics.
fn order_viewports_by_contract(viewports: &mut Vec<String>, contract_order: &[String]) {
    if contract_order.is_empty() || viewports.len() < 2 {
        return;
    }

    // Rank each viewport by its contract position (unlisted -> usize::MAX, so it
    // sorts last); break ties by original index for a deterministic permutation.
    let mut ranked: Vec<(usize, usize)> = (0..viewports.len())
        .map(|index| {
            let rank = contract_order
                .iter()
                .position(|candidate| *candidate == viewports[index])
                .unwrap_or(usize::MAX);
            (rank, index)
        })
        .collect();
    ranked.sort();

    let mut ordered = Vec::with_capacity(viewports.len());
    for (_, index) in &ranked {
        ordered.push(viewports[*index].clone());
    }
    *viewports = ordered;
}

#[cfg(test)]
mod tests {
    use super::*;
    use artx_domain_tokens::ast::TokenType;
    use artx_domain_tokens::ast::{ResolvedToken, TokenRegistry, TokenValue};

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

        let container = crate::container::Container::new();
        let source = container.get_tokens_file_source();
        let dtcg = container.dtcg_writer();
        let err = ingest(source.as_ref(), &domain, dtcg, &[]).unwrap_err();
        assert!(
            err.to_string()
                .contains("Domain source requires either 'config' or 'resolver'"),
            "unexpected error: {err}"
        );
    }

    /// Proves the two-stage Figma flow end-to-end **offline**: a responsive
    /// `TokenRegistry` (as the Figma adapter would emit it, one token per
    /// breakpoint scope) is materialized to DTCG schema files and then
    /// re-ingested through the DTCG resolver — the same path a hand-authored
    /// `file` domain uses. No network is touched.
    #[test]
    fn materialize_and_reingest_round_trips_responsive_figma_registry() {
        // Mimics a responsive registry the way the DTCG materializer emits it —
        // one token per viewport (vps + vpm), tagged via `scope` — then proves
        // the materialize + re-ingest path reproduces it, exactly as a
        // hand-authored `file` domain does.
        let registry = TokenRegistry {
            tokens: vec![
                resolved("type.body.fontSize", Some("vps"), 0.85),
                resolved("type.body.fontSize", Some("vpm"), 1.0),
            ],
            metadata: Default::default(),
        };

        let dir = std::env::temp_dir().join(format!("artx-figma-ingest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let domain = figma_domain(&dir);
        let container = crate::container::Container::new();
        let source = container.get_tokens_file_source();
        let dtcg = container.dtcg_writer();

        // Phase 2 + 3: materialize + re-ingest (the offline-testable half),
        // driving the cascade with a contract-ordered viewport list.
        let viewport_order = vec!["vps".to_string(), "vpm".to_string()];
        let reingested =
            materialize_and_reingest(source.as_ref(), &domain, dtcg, registry, &viewport_order)
                .expect("materialize + re-ingest should succeed offline");

        // The DTCG files were written to `tokens_dir` (not `dir` itself) for
        // documentation + composition, named after the domain's output filename.
        let tokens_dir = dir.join("src").join("tokens").join("typography");
        assert!(
            tokens_dir.join("typography.resolver.json").exists(),
            "resolver file not written"
        );
        assert!(
            tokens_dir.join("typography.vp-0-base.json").exists(),
            "base file not written"
        );
        // The first viewport (vps) merges into the base file; only vpm gets an
        // override file, numbered after it.
        assert!(
            tokens_dir.join("typography.vp-1-vpm.json").exists(),
            "vpm override file not written"
        );

        // Re-ingested through the resolver: per-viewport values are reproduced
        // with `scope` set, proving the Figma path resolves breakpoints the same
        // way the file path does.
        let vps = reingested
            .tokens
            .iter()
            .find(|t| t.path == "type.body.fontSize" && t.scope.as_deref() == Some("vps"))
            .expect("vps token missing after re-ingest");
        let vpm = reingested
            .tokens
            .iter()
            .find(|t| t.path == "type.body.fontSize" && t.scope.as_deref() == Some("vpm"))
            .expect("vpm token missing after re-ingest");

        if let TokenValue::Dimension(d) = &vps.value {
            assert!((d.value - 0.85).abs() < f64::EPSILON);
        } else {
            panic!("expected Dimension for vps, got {:?}", vps.value);
        }
        if let TokenValue::Dimension(d) = &vpm.value {
            assert!((d.value - 1.0).abs() < f64::EPSILON);
        } else {
            panic!("expected Dimension for vpm, got {:?}", vpm.value);
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Builds a Figma-sourced `DomainConfig` whose `tokens_dir` points at `dir`.
    fn figma_domain(dir: &std::path::Path) -> crate::config::DomainConfig {
        crate::config::DomainConfig {
            generate: None,
            source: crate::config::SourceConfig {
                source_type: crate::config::SourceType::Figma,
                config: None,
                scales: None,
                breakpoints: None,
                overrides: vec![],
                resolver: None,
                viewport_modifier: "viewport".to_string(),
                figma: Some(crate::config::FigmaSourceConfig {
                    file_key: "fixture-file".to_string(),
                    pat_env: "FIGMA_PAT".to_string(),
                    collections: vec![],
                    scope_filter: vec![],
                    mode_map: Default::default(),
                    published_only: false,
                    mode: None,
                    base_url: String::new(),
                    types: vec![],
                    tokens_dir: dir.join("src").join("tokens").join("typography"),
                }),
            },
            output: crate::config::OutputConfig {
                directory: std::path::PathBuf::from("./build"),
                filename: "typography".to_string(),
                formats: vec![],
                paths: Default::default(),
            },
            naming: crate::config::NamingConfig {
                static_pattern: None,
                working_pattern: None,
            },
            subject: "fluid".to_string(),
        }
    }

    fn resolved(path: &str, scope: Option<&str>, value: f64) -> ResolvedToken {
        use artx_domain_tokens::ast::DimensionValue;
        ResolvedToken {
            path: path.to_string(),
            name: path.rsplit('.').next().unwrap_or(path).to_string(),
            token_type: TokenType::Dimension,
            value: TokenValue::Dimension(DimensionValue {
                value,
                unit: "rem".to_string(),
            }),
            scope: scope.map(|s| s.to_string()),
            description: None,
        }
    }
}

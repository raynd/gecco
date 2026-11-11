//! Configured file retrieval and DTCG materialization/re-ingestion.

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use artx_application_tokens::TokenLoader;
use artx_domain_tokens::ast::{collect_viewports, project_registry_tokens, TokenRegistry};
use artx_port_inbound::TokenSource;
use artx_port_outbound::dtcg::{resolver_file_name, static_file_name};
use artx_port_outbound::DtcgWriter;

use crate::{parse_file_with_source, resolver};

/// A resolver takes precedence over a plain config file and its overrides.
pub struct FileTokenLoader {
    pub parser: Arc<dyn TokenSource>,
    pub config: Option<PathBuf>,
    pub resolver: Option<PathBuf>,
    pub overrides: Vec<PathBuf>,
    pub viewport_modifier: String,
}

impl TokenLoader for FileTokenLoader {
    fn load(&self, viewport_order: &[String]) -> Result<TokenRegistry> {
        if let Some(path) = &self.resolver {
            return resolver::resolve_responsive(path, &self.viewport_modifier, viewport_order)
                .with_context(|| format!("Failed to resolve: {}", path.display()));
        }

        let path = self.config.as_ref().ok_or_else(|| {
            anyhow::anyhow!("Domain source requires either 'config' or 'resolver'")
        })?;
        let mut merged = parse_file_with_source(self.parser.as_ref(), path)
            .with_context(|| format!("Failed to parse: {}", path.display()))?;
        for path in &self.overrides {
            let registry = parse_file_with_source(self.parser.as_ref(), path)
                .with_context(|| format!("Failed to parse override: {}", path.display()))?;
            merged = artx_domain_tokens::merge_override(merged, registry);
        }
        Ok(merged)
    }

    fn name(&self) -> &'static str {
        "file"
    }
}

/// Materialize a configured upstream loader and re-read it through the same
/// file/resolver path as hand-authored tokens. No concrete upstream or writer
/// implementation is required; the composition root supplies both.
pub struct MaterializedTokenLoader<'a> {
    pub input: Box<dyn TokenLoader + 'a>,
    pub parser: Arc<dyn TokenSource>,
    pub writer: &'a dyn DtcgWriter,
    pub directory: PathBuf,
    pub filename: String,
    pub viewport_modifier: String,
}

impl TokenLoader for MaterializedTokenLoader<'_> {
    fn load(&self, viewport_order: &[String]) -> Result<TokenRegistry> {
        let registry = self.input.load(viewport_order)?;
        let name = if self.filename.is_empty() {
            "tokens"
        } else {
            &self.filename
        };
        let mut viewports = collect_viewports(&project_registry_tokens(&registry));
        order_viewports_by_contract(&mut viewports, viewport_order);
        self.writer
            .write_responsive(&self.directory, name, &registry, &viewports)
            .with_context(|| {
                format!(
                    "Failed to materialize DTCG schema files for {} domain",
                    self.input.name()
                )
            })?;

        let resolver_path = self.directory.join(resolver_file_name(name));
        if resolver_path.exists() {
            return resolver::resolve_responsive(
                &resolver_path,
                &self.viewport_modifier,
                viewport_order,
            )
            .with_context(|| format!("Failed to resolve: {}", resolver_path.display()));
        }

        let base_path = self.directory.join(static_file_name(name));
        parse_file_with_source(self.parser.as_ref(), &base_path).with_context(|| {
            format!(
                "Failed to parse materialized base file {}",
                base_path.display()
            )
        })
    }

    fn name(&self) -> &'static str {
        self.input.name()
    }
}

/// Contracted viewports come first; unlisted ones retain appearance order.
fn order_viewports_by_contract(viewports: &mut Vec<String>, contract_order: &[String]) {
    if contract_order.is_empty() || viewports.len() < 2 {
        return;
    }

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
    *viewports = ranked
        .into_iter()
        .map(|(_, index)| viewports[index].clone())
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DtcgAdapter;
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Input {
        fails: bool,
    }

    impl TokenLoader for Input {
        fn load(&self, viewport_order: &[String]) -> Result<TokenRegistry> {
            assert_eq!(viewport_order, ["small", "large"]);
            if self.fails {
                anyhow::bail!("fetch failed");
            }
            Ok(TokenRegistry::new())
        }

        fn name(&self) -> &'static str {
            "fixture"
        }
    }

    struct FailingWriter(AtomicUsize);

    impl DtcgWriter for FailingWriter {
        fn write_responsive(
            &self,
            _dir: &Path,
            _name: &str,
            _registry: &TokenRegistry,
            _viewports: &[String],
        ) -> Result<Vec<PathBuf>> {
            self.0.fetch_add(1, Ordering::Relaxed);
            anyhow::bail!("write failed");
        }

        fn name(&self) -> &'static str {
            "failing"
        }
    }

    #[test]
    fn file_loader_requires_a_config_or_resolver() {
        let loader = FileTokenLoader {
            parser: Arc::new(DtcgAdapter),
            config: None,
            resolver: None,
            overrides: Vec::new(),
            viewport_modifier: "viewport".into(),
        };
        let error = loader.load(&[]).unwrap_err();
        assert_eq!(
            error.to_string(),
            "Domain source requires either 'config' or 'resolver'"
        );
    }

    #[test]
    fn failed_fetch_does_not_materialize_and_failed_write_does_not_reingest() {
        for fails in [true, false] {
            let writer = FailingWriter(AtomicUsize::new(0));
            let loader = MaterializedTokenLoader {
                input: Box::new(Input { fails }),
                parser: Arc::new(DtcgAdapter),
                writer: &writer,
                directory: PathBuf::from("unused"),
                filename: "tokens".into(),
                viewport_modifier: "viewport".into(),
            };
            let error = loader.load(&["small".into(), "large".into()]).unwrap_err();
            if fails {
                assert_eq!(error.to_string(), "fetch failed");
                assert_eq!(writer.0.load(Ordering::Relaxed), 0);
            } else {
                assert_eq!(
                    error.to_string(),
                    "Failed to materialize DTCG schema files for fixture domain"
                );
                assert_eq!(error.root_cause().to_string(), "write failed");
                assert_eq!(writer.0.load(Ordering::Relaxed), 1);
            }
        }
    }
}

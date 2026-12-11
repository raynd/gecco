//! Dependency Injection container for Gecco CLI.
//!
//! This container manages the concrete implementations of ports, allowing
//! the CLI to switch adapters without changing business logic in commands.

use adapter_sink_fs::FileSystemSink;
use adapter_tokens_figma::FigmaTokenLoader;
use adapter_tokens_file::{FileTokenLoader, MaterializedTokenLoader};
use application_components::{
    ComponentRenderer, ComponentRendererRegistry, ComponentSpecLoader, TokenCatalogSource,
};
use application_tokens::TokenLoader;
use composition_components::ComponentAdapters;
use composition_tokens::TokenAdapters;
use port_outbound::{DtcgWriter, FileSink, TokenRenderer};
use port_token_parser::TokenSource;
use std::collections::HashMap;
use std::sync::Arc;

use crate::config::{DomainConfig, FigmaSourceConfig, SourceType};

mod build;
mod commands;

/// The Composition Root's dependency container.
pub struct Container {
    tokens: TokenAdapters,
    components: ComponentAdapters,
    sinks: HashMap<String, Arc<dyn FileSink>>,
}

impl Container {
    /// Initialize the container with concrete production adapters.
    pub fn new() -> Self {
        let mut sinks = HashMap::new();
        sinks.insert(
            "fs".to_string(),
            Arc::new(FileSystemSink) as Arc<dyn FileSink>,
        );

        Self {
            tokens: TokenAdapters::default(),
            components: ComponentAdapters::default(),
            sinks,
        }
    }

    /// Returns the DTCG schema-file writer used to materialize Figma-sourced
    /// domains into on-disk DTCG schema files before they flow through the
    /// file/resolver ingest path.
    pub fn dtcg_writer(&self) -> &dyn DtcgWriter {
        self.tokens.dtcg_writer()
    }

    /// Compose an already configured source behind the application retrieval port.
    pub fn token_loader(&self, domain: &DomainConfig) -> anyhow::Result<Box<dyn TokenLoader + '_>> {
        compose_token_loader(self.get_tokens_file_source(), self.dtcg_writer(), domain)
    }

    /// Returns the source adapter for file-based tokens (DTCG).
    pub fn get_tokens_file_source(&self) -> Arc<dyn TokenSource> {
        self.source("file").expect("file source registered")
    }

    /// Returns the sink for filesystem output.
    pub fn get_sink(&self) -> Arc<dyn FileSink> {
        self.sink_by_name("fs").expect("fs sink registered")
    }

    /// Lookup a token source by name.
    pub fn source(&self, name: &str) -> Option<Arc<dyn TokenSource>> {
        self.tokens.source(name)
    }

    /// Lookup a token renderer by format name.
    /// Supports both "format" (legacy) and "domain|format" naming schemes.
    pub fn renderer(&self, name: &str) -> Option<&Box<dyn TokenRenderer>> {
        self.tokens.renderer(name)
    }

    /// Lookup a sink by name.
    pub fn sink_by_name(&self, name: &str) -> Option<Arc<dyn FileSink>> {
        self.sinks.get(name).cloned()
    }

    /// Access the domain handler registry.
    pub fn handlers(&self) -> &domain_tokens::handlers::DomainRegistry {
        self.tokens.handlers()
    }

    /// The component specification source adapter (JSON).
    pub fn component_spec_source(&self) -> &dyn ComponentSpecLoader {
        self.components.component_spec_source()
    }

    /// A component renderer by target name (e.g. "react", "handlebars").
    pub fn component_renderer(&self, target: &str) -> &dyn ComponentRenderer {
        self.components.component_renderer(target)
    }

    pub fn token_catalog_source(&self) -> &dyn TokenCatalogSource {
        self.components.token_catalog_source()
    }

    /// The available component target names, sorted.
    pub fn component_targets(&self) -> Vec<&str> {
        self.components.component_targets()
    }
}

impl ComponentRendererRegistry for Container {
    fn renderer(&self, target: &str) -> Option<&dyn ComponentRenderer> {
        self.components.renderer(target)
    }
}

fn compose_token_loader<'a>(
    parser: Arc<dyn TokenSource>,
    writer: &'a dyn DtcgWriter,
    domain: &DomainConfig,
) -> anyhow::Result<Box<dyn TokenLoader + 'a>> {
    match domain.source.source_type {
        SourceType::File => Ok(Box::new(FileTokenLoader {
            parser,
            config: domain.source.config.clone(),
            resolver: domain.source.resolver.clone(),
            overrides: domain.source.overrides.clone(),
            viewport_modifier: domain.source.viewport_modifier.clone(),
        })),
        SourceType::Figma => {
            let figma = domain.source.figma.as_ref().ok_or_else(|| {
                anyhow::anyhow!(
                    "Domain source.type is 'figma' but source.figma config block is missing"
                )
            })?;
            let input = figma_loader(figma);
            Ok(Box::new(MaterializedTokenLoader {
                input: Box::new(input),
                parser,
                writer,
                directory: figma.tokens_dir.clone(),
                filename: domain.output.filename.clone(),
                viewport_modifier: domain.source.viewport_modifier.clone(),
            }))
        }
    }
}

fn figma_loader(figma: &FigmaSourceConfig) -> FigmaTokenLoader {
    FigmaTokenLoader {
        file_key: figma.file_key.clone(),
        pat_env: figma.pat_env.clone(),
        options: figma.to_source_options(),
        mode: figma.mode.clone(),
    }
}

#[cfg(feature = "domain-renderers")]
pub use composition_tokens::domain_renderers;

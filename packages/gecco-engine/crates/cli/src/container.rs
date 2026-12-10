//! Dependency Injection container for Gecco CLI.
//!
//! This container manages the concrete implementations of ports, allowing
//! the CLI to switch adapters without changing business logic in commands.

use adapter_render_colors::ColorsRenderer;
use adapter_render_css::CssRenderer;
use adapter_render_dtcg::DtcgFileWriter;
use adapter_render_js::JsRenderer;
use adapter_render_json::JsonRenderer;
use adapter_render_layout_stage::LayoutStageRenderer;
use adapter_render_manifest::ManifestRenderer;
use adapter_render_native_html::NativeHtmlRenderer;
use adapter_render_scss::ScssRenderer;
use adapter_render_spacing::SpacingRenderer;
use adapter_render_storybook::StorybookRenderer;
use adapter_render_typography::TypographyRenderer;
use adapter_sink_fs::FileSystemSink;
use adapter_tokens_figma::{FigmaAdapter, FigmaTokenLoader};
use adapter_tokens_file::{DtcgAdapter, FileTokenLoader, MaterializedTokenLoader};
use application_components::{
    ComponentRenderer, ComponentRendererRegistry, ComponentSpecLoader, TokenCatalogSource,
};
use application_tokens::TokenLoader;
use port_inbound::TokenSource;
use port_outbound::{DtcgWriter, FileSink, TokenRenderer};
use std::collections::HashMap;
use std::sync::Arc;

use crate::config::{DomainConfig, FigmaSourceConfig, SourceType};
use crate::handlers::initialize_handlers;

mod build;
mod commands;

/// The Composition Root's dependency container.
pub struct Container {
    sources: HashMap<String, Arc<dyn TokenSource>>,
    renderers: HashMap<String, Box<dyn TokenRenderer>>,
    sinks: HashMap<String, Arc<dyn FileSink>>,
    dtcg_writer: Box<dyn DtcgWriter>,
    handlers: domain_tokens::handlers::DomainRegistry,
    component_sources: HashMap<String, Box<dyn ComponentSpecLoader>>,
    component_renderers: HashMap<String, Box<dyn ComponentRenderer>>,
    token_catalog_source: Box<dyn TokenCatalogSource>,
}

impl Container {
    /// Initialize the container with concrete production adapters.
    pub fn new() -> Self {
        let mut sources = HashMap::new();
        sources.insert(
            "file".to_string(),
            Arc::new(DtcgAdapter) as Arc<dyn TokenSource>,
        );
        sources.insert(
            "figma".to_string(),
            Arc::new(FigmaAdapter) as Arc<dyn TokenSource>,
        );

        let mut renderers = HashMap::new();

        // Domain-specific renderers for layout-stage
        renderers.insert(
            "layout-stage|css".to_string(),
            Box::new(LayoutStageRenderer::new("css")) as Box<dyn TokenRenderer>,
        );
        renderers.insert(
            "layout-stage|scss".to_string(),
            Box::new(LayoutStageRenderer::new("scss")) as Box<dyn TokenRenderer>,
        );

        // Domain-specific renderers for colors
        renderers.insert(
            "colors|css".to_string(),
            Box::new(ColorsRenderer::new("css")) as Box<dyn TokenRenderer>,
        );
        renderers.insert(
            "colors|scss".to_string(),
            Box::new(ColorsRenderer::new("scss")) as Box<dyn TokenRenderer>,
        );
        renderers.insert(
            "colors|js".to_string(),
            Box::new(ColorsRenderer::new("js")) as Box<dyn TokenRenderer>,
        );

        // Domain-specific renderers for typography
        renderers.insert(
            "typography|css".to_string(),
            Box::new(TypographyRenderer::new("css")) as Box<dyn TokenRenderer>,
        );
        renderers.insert(
            "typography|scss".to_string(),
            Box::new(TypographyRenderer::new("scss")) as Box<dyn TokenRenderer>,
        );
        renderers.insert(
            "typography|js".to_string(),
            Box::new(TypographyRenderer::new("js")) as Box<dyn TokenRenderer>,
        );

        // Domain-specific renderers for spacing
        renderers.insert(
            "spacing|css".to_string(),
            Box::new(SpacingRenderer::new("css")) as Box<dyn TokenRenderer>,
        );
        renderers.insert(
            "spacing|scss".to_string(),
            Box::new(SpacingRenderer::new("scss")) as Box<dyn TokenRenderer>,
        );

        // Domain-agnostic renderers (can be used for any domain)
        renderers.insert(
            "manifest|json".to_string(),
            Box::new(ManifestRenderer::new("json")) as Box<dyn TokenRenderer>,
        );

        // Fallback renderers for backwards compatibility
        renderers.insert(
            "css".to_string(),
            Box::new(CssRenderer) as Box<dyn TokenRenderer>,
        );
        renderers.insert(
            "scss".to_string(),
            Box::new(ScssRenderer) as Box<dyn TokenRenderer>,
        );
        renderers.insert(
            "js".to_string(),
            Box::new(JsRenderer) as Box<dyn TokenRenderer>,
        );
        renderers.insert(
            "json".to_string(),
            Box::new(JsonRenderer) as Box<dyn TokenRenderer>,
        );
        renderers.insert(
            "manifest".to_string(),
            Box::new(ManifestRenderer::new("json")) as Box<dyn TokenRenderer>,
        );
        renderers.insert(
            "catalog".to_string(),
            Box::new(adapter_render_token_catalog::TokenCatalogRenderer) as Box<dyn TokenRenderer>,
        );
        renderers.insert(
            "storybook".to_string(),
            Box::new(StorybookRenderer) as Box<dyn TokenRenderer>,
        );
        renderers.insert(
            "layout-stage".to_string(),
            Box::new(LayoutStageRenderer::new("css")) as Box<dyn TokenRenderer>,
        );

        let mut sinks = HashMap::new();
        sinks.insert(
            "fs".to_string(),
            Arc::new(FileSystemSink) as Arc<dyn FileSink>,
        );

        let mut component_sources = HashMap::new();
        component_sources.insert(
            "json".to_string(),
            Box::new(adapter_components_json::JsonAdapter::strict())
                as Box<dyn ComponentSpecLoader>,
        );

        let mut component_renderers = HashMap::new();
        component_renderers.insert(
            "react".to_string(),
            Box::new(adapter_render_react::ReactRenderer::default()) as Box<dyn ComponentRenderer>,
        );
        component_renderers.insert(
            "handlebars".to_string(),
            Box::new(adapter_render_hbs::HandlebarsRenderer::default())
                as Box<dyn ComponentRenderer>,
        );
        component_renderers.insert(
            "native-html".to_string(),
            Box::new(NativeHtmlRenderer::default()) as Box<dyn ComponentRenderer>,
        );

        Self {
            sources,
            renderers,
            sinks,
            dtcg_writer: Box::new(DtcgFileWriter),
            handlers: initialize_handlers(),
            component_sources,
            component_renderers,
            token_catalog_source: Box::new(adapter_token_catalog_source::JsonTokenCatalogSource),
        }
    }

    /// Returns the DTCG schema-file writer used to materialize Figma-sourced
    /// domains into on-disk DTCG schema files before they flow through the
    /// file/resolver ingest path.
    pub fn dtcg_writer(&self) -> &dyn DtcgWriter {
        &*self.dtcg_writer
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
        self.sources.get(name).cloned()
    }

    /// Lookup a token renderer by format name.
    /// Supports both "format" (legacy) and "domain|format" naming schemes.
    pub fn renderer(&self, name: &str) -> Option<&Box<dyn TokenRenderer>> {
        // First try exact match (domain|format or just format)
        if let Some(renderer) = self.renderers.get(name) {
            return Some(renderer);
        }

        // Fall back to format-only lookup for backwards compatibility
        self.renderers.get(name)
    }

    /// Lookup a sink by name.
    pub fn sink_by_name(&self, name: &str) -> Option<Arc<dyn FileSink>> {
        self.sinks.get(name).cloned()
    }

    /// Access the domain handler registry.
    pub fn handlers(&self) -> &domain_tokens::handlers::DomainRegistry {
        &self.handlers
    }

    /// The component specification source adapter (JSON).
    pub fn component_spec_source(&self) -> &dyn ComponentSpecLoader {
        self.component_sources
            .get("json")
            .map(|s| s.as_ref())
            .expect("component json source registered")
    }

    /// A component renderer by target name (e.g. "react", "handlebars").
    pub fn component_renderer(&self, target: &str) -> &dyn ComponentRenderer {
        self.component_renderers
            .get(target)
            .map(|r| r.as_ref())
            .unwrap_or_else(|| panic!("no component renderer for target '{target}'"))
    }

    pub fn token_catalog_source(&self) -> &dyn TokenCatalogSource {
        self.token_catalog_source.as_ref()
    }

    /// The available component target names, sorted.
    pub fn component_targets(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .component_renderers
            .keys()
            .map(String::as_str)
            .collect();
        names.sort();
        names
    }
}

impl ComponentRendererRegistry for Container {
    fn renderer(&self, target: &str) -> Option<&dyn ComponentRenderer> {
        self.component_renderers
            .get(target)
            .map(|renderer| renderer.as_ref())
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
pub mod domain_renderers {
    pub use adapter_render_colors::ColorsRenderer;
    pub use adapter_render_spacing::SpacingRenderer;
    pub use adapter_render_typography::TypographyRenderer;
}

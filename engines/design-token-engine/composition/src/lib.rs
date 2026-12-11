//! Standard token adapters. Project-specific configuration belongs to the caller.
use adapter_render_colors::ColorsRenderer;
use adapter_render_css::CssRenderer;
use adapter_render_dtcg::DtcgFileWriter;
use adapter_render_js::JsRenderer;
use adapter_render_json::JsonRenderer;
use adapter_render_layout_stage::LayoutStageRenderer;
use adapter_render_manifest::ManifestRenderer;
use adapter_render_scss::ScssRenderer;
use adapter_render_spacing::SpacingRenderer;
use adapter_render_storybook::StorybookRenderer;
use adapter_render_typography::TypographyRenderer;
use adapter_tokens_figma::FigmaAdapter;
use adapter_tokens_file::DtcgAdapter;
use port_outbound::{DtcgWriter, TokenRenderer};
use port_token_parser::TokenSource;
use std::{collections::HashMap, sync::Arc};
mod handlers;
pub struct TokenAdapters {
    sources: HashMap<String, Arc<dyn TokenSource>>,
    renderers: HashMap<String, Box<dyn TokenRenderer>>,
    dtcg_writer: Box<dyn DtcgWriter>,
    handlers: domain_tokens::handlers::DomainRegistry,
}
impl Default for TokenAdapters {
    fn default() -> Self {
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

        Self {
            sources,
            renderers,
            dtcg_writer: Box::new(DtcgFileWriter),
            handlers: handlers::initialize_handlers(),
        }
    }
}
impl TokenAdapters {
    /// Returns the DTCG schema-file writer used to materialize Figma-sourced
    /// domains into on-disk DTCG schema files before they flow through the
    /// file/resolver ingest path.
    pub fn dtcg_writer(&self) -> &dyn DtcgWriter {
        &*self.dtcg_writer
    }

    /// Lookup a token source by name.
    pub fn source(&self, name: &str) -> Option<Arc<dyn TokenSource>> {
        self.sources.get(name).cloned()
    }

    /// Lookup a token renderer by format name.
    /// Supports both "format" (legacy) and "domain|format" naming schemes.
    pub fn renderer(&self, name: &str) -> Option<&Box<dyn TokenRenderer>> {
        self.renderers.get(name)
    }

    /// Access the domain handler registry.
    pub fn handlers(&self) -> &domain_tokens::handlers::DomainRegistry {
        &self.handlers
    }
}
pub mod domain_renderers {
    pub use adapter_render_colors::ColorsRenderer;
    pub use adapter_render_spacing::SpacingRenderer;
    pub use adapter_render_typography::TypographyRenderer;
}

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
use adapter_tokens_file::DtcgAdapter;
use port_outbound::{DtcgWriter, TokenRenderer};
use port_token_parser::TokenSource;
use std::{collections::HashMap, sync::Arc};
mod build;
mod commands;
pub mod config;
mod handlers;
use adapter_tokens_figma::FigmaTokenLoader;
use adapter_tokens_file::{FileTokenLoader, MaterializedTokenLoader};
pub use application_tokens::ports::inbound::{
    build::BuildOptions,
    clean::CleanEvent,
    convert::ConvertOptions,
    generate::GenerateOptions,
    output::ArtifactOutput,
    report::{BuildEvent, BuildReporter},
    validate::ValidationEvent,
};
use application_tokens::TokenLoader;
use config::{DomainConfig, FigmaSourceConfig, SourceType};
pub struct TokenEngine {
    file_parser: Arc<dyn TokenSource>,
    renderers: HashMap<String, Box<dyn TokenRenderer>>,
    dtcg_writer: Box<dyn DtcgWriter>,
    handlers: domain_tokens::handlers::DomainRegistry,
}
impl Default for TokenEngine {
    fn default() -> Self {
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
            file_parser: Arc::new(DtcgAdapter),
            renderers,
            dtcg_writer: Box::new(DtcgFileWriter),
            handlers: handlers::initialize_handlers(),
        }
    }
}
impl TokenEngine {
    /// Returns the DTCG schema-file writer used to materialize Figma-sourced
    /// domains into on-disk DTCG schema files before they flow through the
    /// file/resolver ingest path.
    fn dtcg_writer(&self) -> &dyn DtcgWriter {
        &*self.dtcg_writer
    }

    fn file_parser(&self) -> Arc<dyn TokenSource> {
        Arc::clone(&self.file_parser)
    }

    /// Access the domain handler registry.
    fn handlers(&self) -> &domain_tokens::handlers::DomainRegistry {
        &self.handlers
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

//! Standard component generator wiring, independent of the CLI and token engine.
use adapter_render_native_html::NativeHtmlRenderer;
pub use application_components::{CompileReport, CompileRequest};
use application_components::{
    ComponentRenderer, ComponentRendererRegistry, ComponentSpecLoader, TokenCatalogSource,
};
use std::collections::HashMap;
pub struct ComponentEngine {
    specs: Box<dyn ComponentSpecLoader>,
    component_renderers: HashMap<String, Box<dyn ComponentRenderer>>,
    token_catalog_source: Box<dyn TokenCatalogSource>,
}
impl Default for ComponentEngine {
    fn default() -> Self {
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
            specs: Box::new(adapter_components_json::JsonAdapter::strict()),
            component_renderers,
            token_catalog_source: Box::new(adapter_token_catalog_source::JsonTokenCatalogSource),
        }
    }
}
impl ComponentEngine {
    pub fn compile(&self, request: &CompileRequest) -> anyhow::Result<CompileReport> {
        application_components::compile_project(
            request,
            self.specs.as_ref(),
            self.token_catalog_source.as_ref(),
            self,
            &adapter_sink_fs::FileSystemSink,
        )
    }
}

impl ComponentRendererRegistry for ComponentEngine {
    fn renderer(&self, target: &str) -> Option<&dyn ComponentRenderer> {
        self.component_renderers
            .get(target)
            .map(|renderer| renderer.as_ref())
    }
}

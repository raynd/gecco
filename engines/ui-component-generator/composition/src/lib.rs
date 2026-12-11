//! Standard component generator wiring, independent of the CLI and token engine.
use adapter_render_native_html::NativeHtmlRenderer;
use application_components::{
    ComponentRenderer, ComponentRendererRegistry, ComponentSpecLoader, TokenCatalogSource,
};
use std::collections::HashMap;
pub struct ComponentAdapters {
    component_sources: HashMap<String, Box<dyn ComponentSpecLoader>>,
    component_renderers: HashMap<String, Box<dyn ComponentRenderer>>,
    token_catalog_source: Box<dyn TokenCatalogSource>,
}
impl Default for ComponentAdapters {
    fn default() -> Self {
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
            component_sources,
            component_renderers,
            token_catalog_source: Box::new(adapter_token_catalog_source::JsonTokenCatalogSource),
        }
    }
}
impl ComponentAdapters {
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

impl ComponentRendererRegistry for ComponentAdapters {
    fn renderer(&self, target: &str) -> Option<&dyn ComponentRenderer> {
        self.component_renderers
            .get(target)
            .map(|renderer| renderer.as_ref())
    }
}

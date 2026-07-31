use anyhow::Result;
use artx_domain_components::ComponentSpec;
use artx_port_outbound::ComponentRenderer;

/// Handlebars template component renderer with Zag.js binding.
/// Transforms Component AST into Handlebars templates with JavaScript data bindings.
#[allow(dead_code)]
pub struct HandlebarsRenderer {
    config: HandlebarsConfig,
}

impl HandlebarsRenderer {
    pub fn new(config: HandlebarsConfig) -> Self {
        Self { config }
    }
}

/// Configuration options for Handlebars rendering.
#[derive(Debug, Clone)]
pub struct HandlebarsConfig {
    /// Output directory structure pattern
    pub output_pattern: String,

    /// Whether to include Zag.js machine bindings
    pub with_zag: bool,

    /// Template file extension (.hbs or .handlebars)
    pub template_extension: String,
}

impl Default for HandlebarsConfig {
    fn default() -> Self {
        Self {
            output_pattern: "templates/components/{{componentName}}/index.hbs".to_string(),
            with_zag: true,
            template_extension: ".hbs".to_string(),
        }
    }
}

impl ComponentRenderer for HandlebarsRenderer {
    fn render_component(&self, _spec: &ComponentSpec) -> Result<String> {
        // Will use self.config.output_pattern, with_zag, and template_extension
        Ok(String::new())
    }

    fn extension(&self) -> &str {
        "hbs"
    }

    fn output_subdir(&self) -> &str {
        "templates/components"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handlebars_renderer_creation() {
        let config = HandlebarsConfig::default();
        let renderer = HandlebarsRenderer::new(config);
        assert_eq!(renderer.extension(), "hbs");
        assert!(renderer.config.with_zag);
    }
}

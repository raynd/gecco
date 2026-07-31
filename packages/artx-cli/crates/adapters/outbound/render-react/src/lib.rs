use anyhow::Result;
use artx_domain_components::ComponentSpec;
use artx_port_outbound::ComponentRenderer;

/// React/TSX component renderer.
/// Transforms Component AST into TSX component implementations with TypeScript types.
#[allow(dead_code)]
pub struct ReactRenderer {
    config: ReactConfig,
}

impl ReactRenderer {
    pub fn new(config: ReactConfig) -> Self {
        Self { config }
    }
}

/// Configuration options for React rendering.
#[derive(Debug, Clone)]
pub struct ReactConfig {
    /// Output directory structure pattern
    pub output_pattern: String,

    /// Whether to generate PropTypes alongside TypeScript
    pub generate_proptypes: bool,

    /// Whether to generate Storybook stories automatically
    pub generate_stories: bool,
}

impl Default for ReactConfig {
    fn default() -> Self {
        Self {
            output_pattern: "components/{{componentName}}/index.tsx".to_string(),
            generate_proptypes: false,
            generate_stories: true,
        }
    }
}

impl ComponentRenderer for ReactRenderer {
    fn render_component(&self, _spec: &ComponentSpec) -> Result<String> {
        // Will use self.config.output_pattern, generate_proptypes, and generate_stories
        Ok(String::new())
    }

    fn extension(&self) -> &str {
        "tsx"
    }

    fn output_subdir(&self) -> &str {
        "components"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_react_renderer_creation() {
        let config = ReactConfig::default();
        let renderer = ReactRenderer::new(config);
        assert_eq!(renderer.extension(), "tsx");
        assert!(renderer.config.generate_stories);
    }
}

//! Driven contracts owned by the component compiler application.

use anyhow::Result;
use domain_components::{CompiledComponent, ComponentSpec, TargetProfile};
use std::path::Path;
use token_catalog::TokenCatalog;

/// Load and parse one component specification.
pub trait ComponentSpecLoader: Send + Sync {
    fn load(&self, path: &Path) -> Result<ComponentSpec>;
}

/// Load the versioned artifact exported by the token compiler.
pub trait TokenCatalogSource: Send + Sync {
    fn load(&self, path: &Path) -> Result<TokenCatalog>;
}

#[derive(Debug, Clone)]
pub struct ResolvedTokenValue {
    pub path: String,
    pub value: String,
    pub token_type: Option<String>,
}

/// Resolve token paths without coupling the component compiler to a token engine.
pub trait TokenResolver: Send + Sync {
    fn resolve(&self, path: &str) -> Option<ResolvedTokenValue>;

    fn name(&self) -> &'static str;
}

/// A rendered component artifact and its companion outputs.
pub struct RenderedArtifact {
    pub code: String,
    pub css: Option<String>,
    pub auxiliary_files: Vec<(String, String)>,
}

impl RenderedArtifact {
    pub fn new(code: String) -> Self {
        Self {
            code,
            css: None,
            auxiliary_files: Vec::new(),
        }
    }
}

/// Render the canonical component IR for one target.
pub trait ComponentRenderer: Send + Sync {
    fn render_component(
        &self,
        compiled: &CompiledComponent,
        target: &TargetProfile,
    ) -> Result<RenderedArtifact>;

    fn target_name(&self) -> &str;
    fn extension(&self) -> &str;

    fn output_subdir(&self) -> &str {
        "components"
    }
}

/// Resolve a renderer by its target identifier.
pub trait ComponentRendererRegistry {
    fn renderer(&self, target: &str) -> Option<&dyn ComponentRenderer>;
}

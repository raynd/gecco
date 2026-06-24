//! SCSS variables renderer for Artx.
//!
//! This adapter implements the `TokenRenderer` port, generating SCSS output
//! with Sass variables for each computed token value.
//!
//! # Output Example
//!
//! ```scss
//! $ds-type-body-copy-vps-font-size: 1.6rem;
//! $ds-type-body-copy-vps-line-height: 1.5;
//! $ds-type-body-copy-vpl-font-size: 1.8rem;
//! $ds-type-body-copy-vpl-line-height: 1.5;
//! ```

use anyhow::Result;

use artx_core::domain::handler::ProcessedTokens;
use artx_core::domain::naming::TokenNaming;
use artx_core::model::{RenderScope, RenderToken, TokenRegistry, project_registry_tokens};
use artx_core::ports::renderer::{RenderContext, TokenRenderer};

/// SCSS variables renderer.
pub struct ScssRenderer;

impl TokenRenderer for ScssRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        _naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        let registry: TokenRegistry = serde_json::from_value(tokens.tokens.clone())?;
        let projected = project_registry_tokens(&registry);
        Ok(render_scss(&projected, &context.prefix, &context.subject))
    }

    fn extension(&self) -> &str {
        "scss"
    }

    fn output_subdir(&self) -> &str {
        "scss"
    }
}

fn render_scss(tokens: &[RenderToken], prefix: &str, subject: &str) -> String {
    let mut output =
        String::from("//\n// Do not edit directly, this file was auto-generated.\n//\n\n");

    for token in tokens {
        let base = match &token.scope {
            RenderScope::Static => format!("{}-{}-{}", prefix, subject, token.name),
            RenderScope::Responsive { viewport } => {
                format!("{}-{}-{}-{}", prefix, subject, token.name, viewport)
            }
        };
        output.push_str(&format!("${}-{}: {};\n", base, token.property, token.value));
    }

    output
}

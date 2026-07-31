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

use artx_domain_tokens::ast::{project_registry_tokens, RenderScope, RenderToken};
use artx_domain_tokens::{ProcessedTokens, TokenNaming};
use artx_port_outbound::{RenderContext, TokenRenderer};

/// SCSS variables renderer.
pub struct ScssRenderer;

impl TokenRenderer for ScssRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        _naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        let projected = project_registry_tokens(&tokens.registry);
        Ok(render_scss(
            &projected,
            &context.prefix,
            &context.subject,
            context,
        ))
    }

    fn extension(&self) -> &str {
        "scss"
    }

    fn output_subdir(&self) -> &str {
        "scss"
    }
}

fn render_scss(
    tokens: &[RenderToken],
    prefix: &str,
    subject: &str,
    context: &RenderContext,
) -> String {
    let mut output =
        String::from("//\n// Do not edit directly, this file was auto-generated.\n//\n\n");

    for token in tokens {
        let base = match &token.scope {
            RenderScope::Static => format!("{}-{}-{}", prefix, subject, token.name),
            RenderScope::Responsive { viewport } => {
                format!(
                    "{}-{}-{}-{}",
                    prefix,
                    subject,
                    token.name,
                    context.output_viewport(viewport)
                )
            }
        };
        output.push_str(&format!("${}-{}: {};\n", base, token.property, token.value));
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn uses_viewport_alias_for_responsive_variables() {
        let tokens = vec![RenderToken {
            name: "body".to_string(),
            group: "type".to_string(),
            property: "font-size".to_string(),
            value: "1rem".to_string(),
            scope: RenderScope::Responsive {
                viewport: "sm".to_string(),
            },
        }];
        let mut viewport_aliases = HashMap::new();
        viewport_aliases.insert("sm".to_string(), "bp-sm".to_string());
        let context = RenderContext {
            prefix: "ds".to_string(),
            subject: "type".to_string(),
            viewports: vec!["sm".to_string()],
            breakpoints: HashMap::new(),
            viewport_aliases,
        };

        let output = render_scss(&tokens, "ds", "type", &context);
        assert!(output.contains("$ds-type-body-bp-sm-font-size: 1rem;"));
    }
}

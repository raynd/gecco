//! ES module renderer for Artx.
//!
//! This adapter implements the `TokenRenderer` port, generating JavaScript
//! ES module output with named exports for each computed token value.
//!
//! # Output Example
//!
//! ```javascript
//! export const DsTypeBodyCopyVpsFontSize = "1.6rem";
//! export const DsTypeBodyCopyVpsLineHeight = "1.5";
//! export const DsTypeBodyCopyVplFontSize = "1.8rem";
//! export const DsTypeBodyCopyVplLineHeight = "1.5";
//! ```

use anyhow::Result;

use artx_domain_tokens::ast::{project_registry_tokens, RenderScope, RenderToken};
use artx_domain_tokens::{ProcessedTokens, TokenNaming};
use artx_port_outbound::{RenderContext, TokenRenderer};

/// ES module renderer.
pub struct JsRenderer;

impl TokenRenderer for JsRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        _naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        let projected = project_registry_tokens(&tokens.registry);
        Ok(render_js(
            &projected,
            &context.prefix,
            &context.subject,
            context,
        ))
    }

    fn extension(&self) -> &str {
        "mjs"
    }

    fn output_subdir(&self) -> &str {
        "js"
    }
}

fn render_js(
    tokens: &[RenderToken],
    prefix: &str,
    subject: &str,
    context: &RenderContext,
) -> String {
    let mut output =
        String::from("/**\n * Do not edit directly, this file was auto-generated.\n */\n\n");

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
        let const_name = to_pascal_case(&base);
        let property_name = to_pascal_case(&token.property);
        // Lowercase hex colors for consistent formatting (#ABC123 → #abc123)
        let value = if token.value.starts_with('#') {
            token.value.to_lowercase()
        } else {
            token.value.clone()
        };
        output.push_str(&format!(
            "export const {}{} = \"{}\";\n",
            const_name, property_name, value
        ));
    }

    output
}

fn to_pascal_case(s: &str) -> String {
    s.split('-')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().to_string() + &chars.as_str().to_lowercase(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn uses_viewport_alias_for_responsive_exports() {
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

        let output = render_js(&tokens, "ds", "type", &context);
        assert!(output.contains("DsTypeBodyBpSmFontSize"));
    }
}

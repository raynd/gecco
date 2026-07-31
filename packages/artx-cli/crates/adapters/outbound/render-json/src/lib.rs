//! JSON renderer for Artx.
//!
//! This adapter implements the `TokenRenderer` port, generating structured
//! JSON output organized by token name and viewport.
//!
//! # Output Example
//!
//! ```json
//! {
//!   "ds-type-body-copy": {
//!     "vps": {
//!       "font-size": "1.6rem",
//!       "line-height": "1.5"
//!     },
//!     "vpl": {
//!       "font-size": "1.8rem",
//!       "line-height": "1.5"
//!     }
//!   }
//! }
//! ```

use anyhow::Result;
use std::collections::HashMap;

use artx_domain_tokens::ast::{project_registry_tokens, RenderScope, RenderToken};
use artx_domain_tokens::{ProcessedTokens, TokenNaming};
use artx_port_outbound::{RenderContext, TokenRenderer};

/// JSON renderer.
pub struct JsonRenderer;

impl TokenRenderer for JsonRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        _naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        let projected = project_registry_tokens(&tokens.registry);
        Ok(render_json(
            &projected,
            &context.prefix,
            &context.subject,
            context,
        ))
    }

    fn extension(&self) -> &str {
        "json"
    }

    fn output_subdir(&self) -> &str {
        "json"
    }
}

fn render_json(
    tokens: &[RenderToken],
    prefix: &str,
    subject: &str,
    context: &RenderContext,
) -> String {
    let mut names_ordered: Vec<&str> = Vec::new();
    let mut by_name: HashMap<&str, Vec<&RenderToken>> = HashMap::new();
    for token in tokens {
        by_name.entry(token.name.as_str()).or_default().push(token);
        if !names_ordered.contains(&token.name.as_str()) {
            names_ordered.push(&token.name);
        }
    }

    let mut output = String::from("{\n");
    let name_count = names_ordered.len();

    for (ni, name) in names_ordered.iter().enumerate() {
        let name_tokens = &by_name[name];
        output.push_str(&format!("  \"{}-{}-{}\": {{\n", prefix, subject, name));

        let mut viewports_ordered: Vec<&str> = Vec::new();
        let mut by_viewport: HashMap<&str, Vec<&RenderToken>> = HashMap::new();
        for token in name_tokens {
            let viewport = token_viewport(token, context);
            by_viewport.entry(viewport).or_default().push(token);
            if !viewports_ordered.contains(&viewport) {
                viewports_ordered.push(viewport);
            }
        }

        let viewport_count = viewports_ordered.len();
        for (vi, viewport) in viewports_ordered.iter().enumerate() {
            let viewport_tokens = &by_viewport[viewport];
            output.push_str(&format!("    \"{}\": {{\n", viewport));

            for (pi, token) in viewport_tokens.iter().enumerate() {
                let comma = if pi < viewport_tokens.len() - 1 {
                    ","
                } else {
                    ""
                };
                output.push_str(&format!(
                    "      \"{}\": \"{}\"{}\n",
                    token.property, token.value, comma
                ));
            }

            if vi < viewport_count - 1 {
                output.push_str("    },\n");
            } else {
                output.push_str("    }\n");
            }
        }

        if ni < name_count - 1 {
            output.push_str("  },\n");
        } else {
            output.push_str("  }\n");
        }
    }

    output.push_str("}\n");
    output
}

fn token_viewport<'a>(token: &'a RenderToken, context: &'a RenderContext) -> &'a str {
    match &token.scope {
        RenderScope::Static => "static",
        RenderScope::Responsive { viewport } => context.output_viewport(viewport),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use artx_domain_tokens::ast::RenderScope;
    use std::collections::HashMap;

    #[test]
    fn renders_responsive_viewport_alias_keys() {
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

        let output = render_json(&tokens, "ds", "type", &context);
        assert!(output.contains("\"bp-sm\""));
        assert!(!output.contains("\"sm\""));
    }
}

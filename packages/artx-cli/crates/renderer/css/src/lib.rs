//! CSS custom properties renderer for Artx.
//!
//! This adapter implements the `TokenRenderer` port, generating CSS output
//! with a two-layer token architecture:
//!
//! 1. **Static layer** — All computed values as viewport-suffixed custom properties
//! 2. **Working layer** — Responsive tokens that switch via media queries
//!
//! # Output Example
//!
//! ```css
//! :root {
//!   --ds-type-body-copy-font-size-vps: 1.6rem;
//!   --ds-type-body-copy-line-height-vps: 1.5;
//!   --ds-type-body-copy-font-size-vpl: 1.8rem;
//!   --ds-type-body-copy-line-height-vpl: 1.5;
//! }
//!
//! :root {
//!   --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vps);
//!   --ds-type-body-copy-line-height: var(--ds-type-body-copy-line-height-vps);
//! }
//!
//! @media (min-width: 992px) {
//!   :root {
//!     --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vpl);
//!     --ds-type-body-copy-line-height: var(--ds-type-body-copy-line-height-vpl);
//!   }
//! }
//! ```

use anyhow::Result;
use std::collections::HashMap;

use artx_core::domain::handler::ProcessedTokens;
use artx_core::domain::naming::{NamingContext, TokenNaming};
use artx_core::model::{RenderScope, RenderToken, project_registry_tokens};
use artx_core::ports::renderer::{RenderContext, TokenRenderer};

/// CSS custom properties renderer.
pub struct CssRenderer;

impl TokenRenderer for CssRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        let projected = project_registry_tokens(&tokens.registry);
        Ok(render_css(
            &projected,
            naming,
            context,
        ))
    }

    fn extension(&self) -> &str {
        "css"
    }

    fn output_subdir(&self) -> &str {
        "css"
    }
}

/// Renders responsive CSS with a two-layer architecture.
///
/// Layer 1 contains all computed values as static custom properties with
/// viewport suffixes. Layer 2 contains working tokens that reference the
/// static values and switch via media queries.
fn render_css(
    tokens: &[RenderToken],
    naming: &TokenNaming,
    context: &RenderContext,
) -> String {
    let mut output =
        String::from("/**\n * Do not edit directly, this file was auto-generated.\n */\n\n");

    let mut names_ordered: Vec<&str> = Vec::new();
    let mut by_name: HashMap<&str, Vec<&RenderToken>> = HashMap::new();
    for token in tokens {
        by_name.entry(token.name.as_str()).or_default().push(token);
        if !names_ordered.contains(&token.name.as_str()) {
            names_ordered.push(&token.name);
        }
    }

    output.push_str(":root {\n");
    for name in &names_ordered {
        let name_tokens = &by_name[name];
        for token in name_tokens {
            let ctx = NamingContext {
                prefix: &context.prefix,
                subject: &context.subject,
                group: &token.group,
                name: &token.name,
                property: &token.property,
                viewport: token_viewport(token, context),
            };
            let var_name = if matches!(token.scope, RenderScope::Responsive { .. }) {
                naming.format_static(&ctx)
            } else {
                naming.format_working(&ctx)
            };
            // Lowercase hex colors for consistent formatting (#ABC123 → #abc123)
            let value = if token.value.starts_with('#') {
                token.value.to_lowercase()
            } else {
                token.value.clone()
            };
            output.push_str(&format!("  --{}: {};\n", var_name, value));
        }
    }
    output.push_str("}\n\n");

    let mut responsive_names_ordered: Vec<&str> = Vec::new();
    let mut responsive_by_name: HashMap<&str, Vec<&RenderToken>> = HashMap::new();
    let mut properties_by_name: HashMap<&str, Vec<&str>> = HashMap::new();
    for token in tokens
        .iter()
        .filter(|token| matches!(token.scope, RenderScope::Responsive { .. }))
    {
        responsive_by_name
            .entry(token.name.as_str())
            .or_default()
            .push(token);
        if !responsive_names_ordered.contains(&token.name.as_str()) {
            responsive_names_ordered.push(&token.name);
        }

        let properties = properties_by_name.entry(token.name.as_str()).or_default();
        if !properties.contains(&token.property.as_str()) {
            properties.push(&token.property);
        }
    }

    if !responsive_names_ordered.is_empty() {
        if let Some(first_vp) = context.viewports.first() {
            let first_vp_out = context.output_viewport(first_vp);
            output.push_str(":root {\n");
            for name in &responsive_names_ordered {
                let name_tokens = &responsive_by_name[name];
                let group = &name_tokens[0].group;

                for property in &properties_by_name[name] {
                    let static_ctx = NamingContext {
                        prefix: &context.prefix,
                        subject: &context.subject,
                        group,
                        name,
                        property,
                        viewport: first_vp_out,
                    };
                    let working_ctx = NamingContext {
                        prefix: &context.prefix,
                        subject: &context.subject,
                        group,
                        name,
                        property,
                        viewport: first_vp_out,
                    };
                    let static_name = naming.format_static(&static_ctx);
                    let working_name = naming.format_working(&working_ctx);
                    output.push_str(&format!("  --{}: var(--{});\n", working_name, static_name));
                }
            }
            output.push_str("}\n");
        }

        for vp in context.viewports.iter().skip(1) {
            if let Some(min_width) = context.breakpoints.get(vp) {
                let vp_out = context.output_viewport(vp);
                output.push_str(&format!("\n@media (min-width: {}) {{\n", min_width));
                output.push_str("  :root {\n");
                for name in &responsive_names_ordered {
                    let name_tokens = &responsive_by_name[name];
                    let group = &name_tokens[0].group;

                    for property in &properties_by_name[name] {
                        let static_ctx = NamingContext {
                            prefix: &context.prefix,
                            subject: &context.subject,
                            group,
                            name,
                            property,
                            viewport: vp_out,
                        };
                        let working_ctx = NamingContext {
                            prefix: &context.prefix,
                            subject: &context.subject,
                            group,
                            name,
                            property,
                            viewport: vp_out,
                        };
                        let static_name = naming.format_static(&static_ctx);
                        let working_name = naming.format_working(&working_ctx);
                        output.push_str(&format!(
                            "    --{}: var(--{});\n",
                            working_name, static_name
                        ));
                    }
                }
                output.push_str("  }\n");
                output.push_str("}\n");
            }
        }
    }

    // Remove trailing newline to avoid biome formatting complaints
    output.trim_end().to_string()
}

fn token_viewport<'a>(token: &'a RenderToken, context: &'a RenderContext) -> &'a str {
    match &token.scope {
        RenderScope::Static => "",
        RenderScope::Responsive { viewport } => context.output_viewport(viewport),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn uses_viewport_alias_for_static_variable_suffixes() {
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
        let naming = TokenNaming::default();

        let output = render_css(&tokens, &naming, &context);
        assert!(output.contains("--ds-type-body-font-size-bp-sm: 1rem;"));
        assert!(output.contains("--ds-type-body-font-size: var(--ds-type-body-font-size-bp-sm);"));
    }
}

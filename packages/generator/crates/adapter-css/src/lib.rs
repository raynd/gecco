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
//!   --ds-type-body-copy-font-size-vpl: 1.8rem;
//! }
//!
//! :root {
//!   --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vps);
//! }
//!
//! @media (min-width: 992px) {
//!   :root {
//!     --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vpl);
//!   }
//! }
//! ```

use anyhow::Result;
use std::collections::HashMap;

use generator_core::domain::models::ComputedToken;
use generator_core::domain::naming::{NamingContext, TokenNaming};
use generator_core::ports::renderer::{RenderContext, TokenRenderer};

/// CSS custom properties renderer.
pub struct CssRenderer;

impl TokenRenderer for CssRenderer {
    fn render(
        &self,
        tokens: &[ComputedToken],
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        Ok(render_css(
            tokens,
            naming,
            &context.subject,
            &context.prefix,
            &context.viewports,
            &context.breakpoints,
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
    tokens: &[ComputedToken],
    naming: &TokenNaming,
    subject: &str,
    prefix: &str,
    viewports: &[String],
    breakpoints: &HashMap<String, String>,
) -> String {
    let mut output =
        String::from("/**\n * Do not edit directly, this file was auto-generated.\n */\n\n");

    let mut names_ordered: Vec<&str> = Vec::new();
    let mut by_name: HashMap<&str, Vec<&ComputedToken>> = HashMap::new();
    for token in tokens {
        by_name.entry(token.name.as_str()).or_default().push(token);
        if !names_ordered.contains(&token.name.as_str()) {
            names_ordered.push(&token.name);
        }
    }

    output.push_str(":root {\n");
    for name in &names_ordered {
        let type_tokens = &by_name[name];
        for token in type_tokens {
            let ctx_base = NamingContext {
                prefix,
                subject,
                group: &token.group,
                name: &token.name,
                property: "",
                viewport: &token.viewport,
            };

            for (property, value) in static_properties(token) {
                let ctx = NamingContext {
                    property,
                    ..ctx_base.clone()
                };
                let var_name = naming.format_static(&ctx);
                output.push_str(&format!("  --{}: {};\n", var_name, value));
            }
        }
    }
    output.push_str("}\n\n");

    if let Some(first_vp) = viewports.first() {
        output.push_str(":root {\n");
        for name in &names_ordered {
            let type_tokens = &by_name[name];
            let group = &type_tokens[0].group;

            for property in PROPERTIES {
                let static_ctx = NamingContext {
                    prefix,
                    subject,
                    group,
                    name,
                    property,
                    viewport: first_vp,
                };
                let working_ctx = NamingContext {
                    prefix,
                    subject,
                    group,
                    name,
                    property,
                    viewport: first_vp,
                };
                let static_name = naming.format_static(&static_ctx);
                let working_name = naming.format_working(&working_ctx);
                output.push_str(&format!("  --{}: var(--{});\n", working_name, static_name));
            }
        }
        output.push_str("}\n");
    }

    for vp in viewports.iter().skip(1) {
        if let Some(min_width) = breakpoints.get(vp) {
            output.push_str(&format!("\n@media (min-width: {}) {{\n", min_width));
            output.push_str("  :root {\n");
            for name in &names_ordered {
                let type_tokens = &by_name[name];
                let group = &type_tokens[0].group;

                for property in PROPERTIES {
                    let static_ctx = NamingContext {
                        prefix,
                        subject,
                        group,
                        name,
                        property,
                        viewport: vp,
                    };
                    let working_ctx = NamingContext {
                        prefix,
                        subject,
                        group,
                        name,
                        property,
                        viewport: vp,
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

    output
}

/// CSS properties generated per typography token.
const PROPERTIES: &[&str] = &["font-size", "line-height"];

/// Produces (property, formatted_value) pairs for a token's static layer.
fn static_properties(token: &ComputedToken) -> Vec<(&'static str, String)> {
    vec![
        ("font-size", token.font_size.clone()),
        ("line-height", format_num(token.line_height)),
    ]
}

/// Formats a numeric value for CSS output.
fn format_num(v: f64) -> String {
    if v == v.floor() {
        format!("{:.0}", v)
    } else if (v * 100.0).fract().abs() < 0.001 {
        format!("{:.2}", v)
    } else {
        format!("{:.3}", v)
    }
}

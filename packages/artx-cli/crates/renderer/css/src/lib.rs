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
use artx_core::domain::models::{Token, TokenBatch, TokenScope};
use artx_core::domain::naming::{NamingContext, TokenNaming};
use artx_core::ports::renderer::{RenderContext, TokenRenderer};

/// CSS custom properties renderer.
pub struct CssRenderer;

impl TokenRenderer for CssRenderer {
    fn render(
        &self,
        batch: &TokenBatch,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        Ok(render_css(
            batch,
            naming,
            &context.subject,
            &context.prefix,
            &context.viewports,
            &context.breakpoints,
        ))
    }

    fn render_processed(
        &self,
        tokens: &ProcessedTokens,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        // For now, render_processed falls back to the legacy path by converting
        // ProcessedTokens back to TokenBatch. This ensures output parity with v0.5.0.
        // Phase 2.3 will update the pipeline to avoid this conversion.
        let batch: TokenBatch = serde_json::from_value(tokens.tokens.clone())?;
        self.render(&batch, naming, context)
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
    batch: &TokenBatch,
    naming: &TokenNaming,
    subject: &str,
    prefix: &str,
    viewports: &[String],
    breakpoints: &HashMap<String, String>,
) -> String {
    let mut output =
        String::from("/**\n * Do not edit directly, this file was auto-generated.\n */\n\n");

    let mut names_ordered: Vec<&str> = Vec::new();
    let mut by_name: HashMap<&str, Vec<&Token>> = HashMap::new();
    for token in &batch.tokens {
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
                prefix,
                subject,
                group: &token.group,
                name: &token.name,
                property: &token.property,
                viewport: token_viewport(token),
            };
            let var_name = if matches!(token.scope, TokenScope::Responsive { .. }) {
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
    let mut responsive_by_name: HashMap<&str, Vec<&Token>> = HashMap::new();
    let mut properties_by_name: HashMap<&str, Vec<&str>> = HashMap::new();
    for token in batch.responsive_tokens() {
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
        if let Some(first_vp) = viewports.first() {
            output.push_str(":root {\n");
            for name in &responsive_names_ordered {
                let name_tokens = &responsive_by_name[name];
                let group = &name_tokens[0].group;

                for property in &properties_by_name[name] {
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
                for name in &responsive_names_ordered {
                    let name_tokens = &responsive_by_name[name];
                    let group = &name_tokens[0].group;

                    for property in &properties_by_name[name] {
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
    }

    // Remove trailing newline to avoid biome formatting complaints
    output.trim_end().to_string()
}

fn token_viewport(token: &Token) -> &str {
    match &token.scope {
        TokenScope::Static => "",
        TokenScope::Responsive { viewport } => viewport,
    }
}

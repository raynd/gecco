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

use artx_core::domain::handler::ProcessedTokens;
use artx_core::domain::models::{TokenBatch, TokenScope};
use artx_core::domain::naming::TokenNaming;
use artx_core::ports::renderer::{RenderContext, TokenRenderer};

/// ES module renderer.
pub struct JsRenderer;

impl TokenRenderer for JsRenderer {
    fn render(
        &self,
        batch: &TokenBatch,
        _naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        Ok(render_js(batch, &context.prefix, &context.subject))
    }

    fn render_processed(
        &self,
        tokens: &ProcessedTokens,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        let batch: TokenBatch = serde_json::from_value(tokens.tokens.clone())?;
        self.render(&batch, naming, context)
    }

    fn extension(&self) -> &str {
        "mjs"
    }

    fn output_subdir(&self) -> &str {
        "js"
    }
}

fn render_js(batch: &TokenBatch, prefix: &str, subject: &str) -> String {
    let mut output =
        String::from("/**\n * Do not edit directly, this file was auto-generated.\n */\n\n");

    for token in &batch.tokens {
        let base = match &token.scope {
            TokenScope::Static => format!("{}-{}-{}", prefix, subject, token.name),
            TokenScope::Responsive { viewport } => {
                format!("{}-{}-{}-{}", prefix, subject, token.name, viewport)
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

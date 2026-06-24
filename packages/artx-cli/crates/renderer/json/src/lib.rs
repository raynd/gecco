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

use artx_core::domain::handler::ProcessedTokens;
use artx_core::domain::models::{Token, TokenBatch, TokenScope};
use artx_core::domain::naming::TokenNaming;
use artx_core::ports::renderer::{RenderContext, TokenRenderer};

/// JSON renderer.
pub struct JsonRenderer;

impl TokenRenderer for JsonRenderer {
    fn render(
        &self,
        batch: &TokenBatch,
        _naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        Ok(render_json(batch, &context.prefix, &context.subject))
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
        "json"
    }

    fn output_subdir(&self) -> &str {
        "json"
    }
}

fn render_json(batch: &TokenBatch, prefix: &str, subject: &str) -> String {
    let mut names_ordered: Vec<&str> = Vec::new();
    let mut by_name: HashMap<&str, Vec<&Token>> = HashMap::new();
    for token in &batch.tokens {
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
        let mut by_viewport: HashMap<&str, Vec<&Token>> = HashMap::new();
        for token in name_tokens {
            let viewport = token_viewport(token);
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
                let comma = if pi < viewport_tokens.len() - 1 { "," } else { "" };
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

fn token_viewport(token: &Token) -> &str {
    match &token.scope {
        TokenScope::Static => "static",
        TokenScope::Responsive { viewport } => viewport,
    }
}

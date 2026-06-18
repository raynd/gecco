//! JSON renderer for Nova.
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

use generator_core::domain::models::ComputedToken;
use generator_core::domain::naming::TokenNaming;
use generator_core::ports::renderer::{RenderContext, TokenRenderer};

/// JSON renderer.
pub struct JsonRenderer;

impl TokenRenderer for JsonRenderer {
    fn render(
        &self,
        tokens: &[ComputedToken],
        _naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        Ok(render_json(tokens, &context.prefix))
    }

    fn extension(&self) -> &str {
        "json"
    }

    fn output_subdir(&self) -> &str {
        "json"
    }
}

fn render_json(tokens: &[ComputedToken], prefix: &str) -> String {
    let mut names_ordered: Vec<&str> = Vec::new();
    let mut by_name: HashMap<&str, Vec<&ComputedToken>> = HashMap::new();
    for token in tokens {
        by_name.entry(token.name.as_str()).or_default().push(token);
        if !names_ordered.contains(&token.name.as_str()) {
            names_ordered.push(&token.name);
        }
    }

    let mut output = String::from("{\n");
    let name_count = names_ordered.len();

    for (ni, name) in names_ordered.iter().enumerate() {
        let type_tokens = &by_name[name];
        output.push_str(&format!("  \"{}-type-{}\": {{\n", prefix, name));

        let vp_count = type_tokens.len();
        for (vi, token) in type_tokens.iter().enumerate() {
            output.push_str(&format!("    \"{}\": {{\n", token.viewport));
            output.push_str(&format!("      \"font-size\": \"{}\",\n", token.font_size));
            output.push_str(&format!(
                "      \"line-height\": \"{}\"\n",
                format_num(token.line_height)
            ));

            if vi < vp_count - 1 {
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

fn format_num(v: f64) -> String {
    if v == v.floor() {
        format!("{:.0}", v)
    } else if (v * 100.0).fract().abs() < 0.001 {
        format!("{:.2}", v)
    } else {
        format!("{:.3}", v)
    }
}

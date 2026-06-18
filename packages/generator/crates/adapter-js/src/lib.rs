//! ES module renderer for Nova.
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

use generator_core::domain::models::ComputedToken;
use generator_core::domain::naming::TokenNaming;
use generator_core::ports::renderer::{RenderContext, TokenRenderer};

/// ES module renderer.
pub struct JsRenderer;

impl TokenRenderer for JsRenderer {
    fn render(
        &self,
        tokens: &[ComputedToken],
        _naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        Ok(render_js(tokens, &context.prefix))
    }

    fn extension(&self) -> &str {
        "mjs"
    }

    fn output_subdir(&self) -> &str {
        "js"
    }
}

fn render_js(tokens: &[ComputedToken], prefix: &str) -> String {
    let mut output =
        String::from("/**\n * Do not edit directly, this file was auto-generated.\n */\n\n");

    for token in tokens {
        let const_name = to_pascal_case(&format!(
            "{}-type-{}-{}",
            prefix, token.name, token.viewport
        ));
        output.push_str(&format!(
            "export const {}FontSize = \"{}\";\n",
            const_name, token.font_size
        ));
        output.push_str(&format!(
            "export const {}LineHeight = \"{}\";\n",
            const_name,
            format_num(token.line_height)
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

fn format_num(v: f64) -> String {
    if v == v.floor() {
        format!("{:.0}", v)
    } else if (v * 100.0).fract().abs() < 0.001 {
        format!("{:.2}", v)
    } else {
        format!("{:.3}", v)
    }
}

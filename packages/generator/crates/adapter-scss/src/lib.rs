//! SCSS variables renderer for Nova.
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

use generator_core::domain::models::ComputedToken;
use generator_core::domain::naming::TokenNaming;
use generator_core::ports::renderer::{RenderContext, TokenRenderer};

/// SCSS variables renderer.
pub struct ScssRenderer;

impl TokenRenderer for ScssRenderer {
    fn render(
        &self,
        tokens: &[ComputedToken],
        _naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        Ok(render_scss(tokens, &context.prefix))
    }

    fn extension(&self) -> &str {
        "scss"
    }

    fn output_subdir(&self) -> &str {
        "scss"
    }
}

fn render_scss(tokens: &[ComputedToken], prefix: &str) -> String {
    let mut output =
        String::from("//\n// Do not edit directly, this file was auto-generated.\n//\n\n");

    for token in tokens {
        let base = format!("{}-type-{}-{}", prefix, token.name, token.viewport);
        output.push_str(&format!("${}-font-size: {};\n", base, token.font_size));
        output.push_str(&format!(
            "${}-line-height: {};\n",
            base,
            format_num(token.line_height)
        ));
    }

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

//! Configured Figma retrieval without CLI configuration or materialization.

use anyhow::{Context, Result};
use artx_application_tokens::TokenLoader;
use artx_domain_tokens::TokenRegistry;

use crate::{fetch_and_transform, FigmaSourceOptions};

pub struct FigmaTokenLoader {
    pub file_key: String,
    pub pat_env: String,
    pub options: FigmaSourceOptions,
    pub mode: Option<String>,
}

impl TokenLoader for FigmaTokenLoader {
    fn load(&self, _viewport_order: &[String]) -> Result<TokenRegistry> {
        fetch_and_transform(
            &self.file_key,
            &self.pat_env,
            &self.options,
            self.mode.as_deref(),
        )
        .with_context(|| format!("Failed to fetch tokens from figma file '{}'", self.file_key))
    }

    fn name(&self) -> &'static str {
        "figma"
    }
}

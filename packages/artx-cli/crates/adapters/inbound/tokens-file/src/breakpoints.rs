//! Optional project-wide and required per-domain breakpoint file retrieval.

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use artx_application_tokens::ports::BreakpointLoader;
use artx_domain_tokens::TokenRegistry;
use artx_port_inbound::TokenSource;

pub struct BreakpointFileLoader {
    pub parser: Arc<dyn TokenSource>,
    pub path: PathBuf,
    pub optional: bool,
}

impl BreakpointLoader for BreakpointFileLoader {
    fn load(&self) -> Result<Option<TokenRegistry>> {
        if self.optional && !self.path.exists() {
            return Ok(None);
        }
        crate::parse_file_with_source(self.parser.as_ref(), &self.path)
            .with_context(|| format!("Failed to parse breakpoints: {}", self.path.display()))
            .map(Some)
    }

    fn label(&self) -> String {
        self.path.display().to_string()
    }
}

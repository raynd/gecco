//! Non-materializing validation retrieval for configured Figma sources.

use crate::FigmaTokenLoader;
use anyhow::{bail, Result};
use artx_application_tokens::ports::{DirectoryProbe, ValidationSource};
use artx_application_tokens::TokenLoader;
use artx_domain_tokens::TokenRegistry;
use std::path::PathBuf;
use std::sync::Arc;

pub struct FigmaValidationInput {
    pub source: FigmaTokenLoader,
    pub directory: PathBuf,
}

pub struct FigmaValidationSource {
    pub domain: String,
    pub input: Option<FigmaValidationInput>,
    pub probe: Arc<dyn DirectoryProbe>,
}

impl FigmaValidationSource {
    fn input(&self) -> Result<&FigmaValidationInput> {
        self.input.as_ref().ok_or_else(|| {
            anyhow::anyhow!(
                "Domain '{}': source.type is 'figma' but source.figma config is missing",
                self.domain
            )
        })
    }
}

impl ValidationSource for FigmaValidationSource {
    fn preflight(&self) -> Result<()> {
        let input = self.input()?;
        if std::env::var(&input.source.pat_env).is_err() {
            bail!(
                "Domain '{}': environment variable '{}' (source.figma.pat_env) is not set",
                self.domain,
                input.source.pat_env
            );
        }
        if let Err(error) = self.probe.ensure_writable(&input.directory) {
            bail!(
                "Domain '{}': source.figma.tokens_dir '{}' is not writable: {}",
                self.domain,
                input.directory.display(),
                error
            );
        }
        Ok(())
    }

    fn load(&self, order: &[String]) -> Result<Option<TokenRegistry>> {
        self.input()?.source.load(order).map(Some)
    }
}

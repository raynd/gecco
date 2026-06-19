//! YAML source adapter for Artx.
//!
//! This adapter implements the `TokenSource` port, reading DTCG-compliant
//! YAML configuration files and converting them to domain models.
//!
//! # File Structure
//!
//! The adapter supports three configuration files:
//!
//! - **typography.yaml** — Main typography token definitions
//! - **scales.yaml** — Modular scale presets (minor-third, major-third, etc.)
//! - **breakpoints.yaml** — Viewport breakpoint definitions
//!
//! # DTCG Compliance
//!
//! Input files follow the W3C Design Tokens Community Group format with
//! vendor extensions under `$extensions.ds` for computation metadata.

mod config;
mod loader;
mod models;

use anyhow::Result;
use std::path::PathBuf;

use generator_core::domain::models::*;
use generator_core::ports::source::TokenSource;

/// YAML-based token source adapter.
///
/// Reads DTCG-compliant YAML configuration files and maps them to domain models.
pub struct YamlSource {
    config_path: PathBuf,
    scales_path: Option<PathBuf>,
    breakpoints_path: Option<PathBuf>,
}

impl YamlSource {
    pub fn new(config_path: PathBuf) -> Self {
        Self {
            config_path,
            scales_path: None,
            breakpoints_path: None,
        }
    }

    pub fn with_scales(mut self, path: PathBuf) -> Self {
        self.scales_path = Some(path);
        self
    }

    pub fn with_breakpoints(mut self, path: PathBuf) -> Self {
        self.breakpoints_path = Some(path);
        self
    }
}

impl TokenSource for YamlSource {
    fn load_typography(&self) -> Result<TypographyInput> {
        let dtcg_config = config::load(&self.config_path)?;

        // Load scales from separate file if provided
        let scales_config = self
            .scales_path
            .as_ref()
            .map(|p| config::load_scales(p))
            .transpose()?;

        // Load breakpoints from separate file if provided
        let breakpoints_config = self
            .breakpoints_path
            .as_ref()
            .map(|p| config::load_breakpoints(p))
            .transpose()?;

        let loaded = loader::load_all(
            &dtcg_config,
            scales_config.as_ref(),
            breakpoints_config.as_ref(),
        )?;

        Ok(map_to_domain(loaded))
    }

    fn validate(&self) -> Result<()> {
        let dtcg_config = config::load(&self.config_path)?;

        let scales_config = self
            .scales_path
            .as_ref()
            .map(|p| config::load_scales(p))
            .transpose()?;

        let breakpoints_config = self
            .breakpoints_path
            .as_ref()
            .map(|p| config::load_breakpoints(p))
            .transpose()?;

        let _ = loader::load_all(
            &dtcg_config,
            scales_config.as_ref(),
            breakpoints_config.as_ref(),
        )?;
        Ok(())
    }
}

/// Map DTCG structures to domain models.
fn map_to_domain(loaded: loader::LoadedData) -> TypographyInput {
    TypographyInput {
        base_font_size: loaded.base_font_size,
        scale: loaded.scale,
        types: loaded
            .types
            .into_iter()
            .map(|t| TypeDefinition {
                name: t.name,
                group: t.group,
                step: t.step,
                responsive: t.responsive,
                line_height: t.line_height,
            })
            .collect(),
        viewports: loaded.viewports,
        breakpoints: loaded.breakpoints,
    }
}

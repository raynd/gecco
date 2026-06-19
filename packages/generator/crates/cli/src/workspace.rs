//! Workspace configuration loader.
//!
//! This module handles loading and parsing the `artx.config.yaml` configuration
//! file. It searches for the config file starting from the current directory
//! and walking up through parent directories.
//!
//! All paths in the configuration are resolved relative to the directory
//! containing the config file, allowing the CLI to be run from any subdirectory.

use serde::Deserialize;
use std::path::{Path, PathBuf};

const CONFIG_FILENAME: &str = "artx.config.yaml";

#[derive(Debug, Deserialize)]
struct RawCliConfig {
    pub typo: Option<RawTypoDefaults>,
}

#[derive(Debug, Deserialize)]
struct RawTypoDefaults {
    pub config: Option<PathBuf>,
    pub scales: Option<PathBuf>,
    pub breakpoints: Option<PathBuf>,
    pub output: Option<PathBuf>,
    pub filename: Option<String>,
    pub prefix: Option<String>,
    pub subject: Option<String>,
    pub naming: Option<RawNamingDefaults>,
}

#[derive(Debug, Deserialize)]
struct RawNamingDefaults {
    /// Static token naming pattern (viewport-suffixed).
    #[serde(rename = "static")]
    pub static_pattern: Option<String>,

    /// Working token naming pattern (responsive-switching).
    pub working: Option<String>,
}

#[derive(Debug)]
pub struct CliConfig {
    pub typo: Option<TypoDefaults>,
}

#[derive(Debug)]
pub struct TypoDefaults {
    pub config: Option<PathBuf>,
    pub scales: Option<PathBuf>,
    pub breakpoints: Option<PathBuf>,
    pub output: Option<PathBuf>,
    pub filename: Option<String>,
    pub prefix: Option<String>,
    pub subject: Option<String>,
    pub naming: Option<NamingDefaults>,
}

#[derive(Debug)]
pub struct NamingDefaults {
    pub static_pattern: Option<String>,
    pub working_pattern: Option<String>,
}

/// Try to locate and parse cli.config.yaml.
/// Walks up from the current directory to find it.
/// Paths in the config are resolved relative to the config file's location.
pub fn load() -> Option<CliConfig> {
    let mut dir = std::env::current_dir().ok()?;
    loop {
        let candidate = dir.join(CONFIG_FILENAME);
        if candidate.exists() {
            let contents = std::fs::read_to_string(&candidate).ok()?;
            let raw: RawCliConfig = serde_yaml::from_str(&contents).ok()?;
            return Some(resolve(raw, &dir));
        }
        if !dir.pop() {
            return None;
        }
    }
}

/// Resolves relative paths against the directory containing artx.config.yaml.
fn resolve(raw: RawCliConfig, base: &Path) -> CliConfig {
    CliConfig {
        typo: raw.typo.map(|t| TypoDefaults {
            config: t.config.map(|p| base.join(p)),
            scales: t.scales.map(|p| base.join(p)),
            breakpoints: t.breakpoints.map(|p| base.join(p)),
            output: t.output.map(|p| base.join(p)),
            filename: t.filename,
            prefix: t.prefix,
            subject: t.subject,
            naming: t.naming.map(|n| NamingDefaults {
                static_pattern: n.static_pattern,
                working_pattern: n.working,
            }),
        }),
    }
}

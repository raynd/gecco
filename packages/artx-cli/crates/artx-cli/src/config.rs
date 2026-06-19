//! Configuration loading and parsing.
//!
//! Handles the new `artx.config.yaml` format with multi-domain support.
//!
//! # Config Format
//!
//! ```yaml
//! # Artx Configuration
//! # See: https://github.com/raynd/artx
//!
//! settings:
//!   prefix: "ds"
//!
//! domains:
//!   typography:
//!     source:
//!       type: yaml
//!       config: ./tokens/typography.yaml
//!       scales: ./tokens/scales.yaml
//!       breakpoints: ./tokens/breakpoints.yaml
//!     output:
//!       directory: ./build/typography
//!       filename: tokens
//!       formats: [css, scss, js, json]
//!     naming:
//!       static: "{prefix}-type-{name}-{property}-{viewport}"
//!       working: "{prefix}-type-{name}-{property}"
//!     subject: type
//! ```

use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const CONFIG_FILENAME: &str = "artx.config.yaml";

/// Raw config as deserialized from YAML (before path resolution).
#[derive(Debug, Deserialize)]
struct RawConfig {
    #[serde(rename = "$schema")]
    #[allow(dead_code)]
    schema: Option<String>,

    settings: Option<RawSettings>,
    domains: Option<HashMap<String, RawDomain>>,

    // Legacy format support (typo: section)
    typo: Option<RawLegacyTypo>,
}

#[derive(Debug, Deserialize)]
struct RawSettings {
    prefix: Option<String>,
    output: Option<PathBuf>,
}

#[derive(Debug, Deserialize)]
struct RawDomain {
    source: RawSource,
    output: RawOutput,
    naming: Option<RawNaming>,
    subject: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawSource {
    #[serde(rename = "type")]
    source_type: String,
    config: PathBuf,
    scales: Option<PathBuf>,
    breakpoints: Option<PathBuf>,
}

#[derive(Debug, Deserialize)]
struct RawOutput {
    directory: PathBuf,
    filename: Option<String>,
    formats: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct RawNaming {
    #[serde(rename = "static")]
    static_pattern: Option<String>,
    working: Option<String>,
}

/// Legacy format support (for backwards compatibility)
#[derive(Debug, Deserialize)]
struct RawLegacyTypo {
    config: Option<PathBuf>,
    scales: Option<PathBuf>,
    breakpoints: Option<PathBuf>,
    output: Option<PathBuf>,
    filename: Option<String>,
    #[allow(dead_code)]
    prefix: Option<String>,
    subject: Option<String>,
    naming: Option<RawNaming>,
}

// ============================================================================
// Resolved Configuration Types
// ============================================================================

/// Fully resolved configuration with absolute paths.
#[derive(Debug, Clone)]
pub struct Config {
    /// Base directory containing artx.config.yaml
    #[allow(dead_code)]
    pub base_dir: PathBuf,

    /// Global settings
    pub settings: Settings,

    /// Domain configurations (e.g., "typography", "colors")
    pub domains: HashMap<String, DomainConfig>,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub prefix: String,
    #[allow(dead_code)]
    pub output: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct DomainConfig {
    pub source: SourceConfig,
    pub output: OutputConfig,
    pub naming: NamingConfig,
    pub subject: String,
}

#[derive(Debug, Clone)]
pub struct SourceConfig {
    pub source_type: SourceType,
    pub config: PathBuf,
    pub scales: Option<PathBuf>,
    pub breakpoints: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceType {
    Yaml,
    Figma,
}

#[derive(Debug, Clone)]
pub struct OutputConfig {
    pub directory: PathBuf,
    pub filename: String,
    pub formats: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct NamingConfig {
    pub static_pattern: Option<String>,
    pub working_pattern: Option<String>,
}

// ============================================================================
// Loading
// ============================================================================

/// Locates and loads the configuration file.
///
/// Searches from the current directory upward for `artx.config.yaml`.
pub fn load() -> Result<Config> {
    let (raw, base_dir) = find_and_parse()?;
    Ok(resolve(raw, &base_dir))
}

/// Loads config from a specific path.
#[allow(dead_code)]
pub fn load_from(path: &Path) -> Result<Config> {
    let contents = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read config: {}", path.display()))?;

    let raw: RawConfig = serde_yaml::from_str(&contents)
        .with_context(|| format!("Failed to parse config: {}", path.display()))?;

    let base_dir = path.parent().unwrap_or(Path::new(".")).to_path_buf();
    Ok(resolve(raw, &base_dir))
}

/// Find and parse config file, walking up directories.
fn find_and_parse() -> Result<(RawConfig, PathBuf)> {
    let mut dir = std::env::current_dir().context("Failed to get current directory")?;

    loop {
        let candidate = dir.join(CONFIG_FILENAME);
        if candidate.exists() {
            let contents = std::fs::read_to_string(&candidate)
                .with_context(|| format!("Failed to read config: {}", candidate.display()))?;

            let raw: RawConfig = serde_yaml::from_str(&contents)
                .with_context(|| format!("Failed to parse config: {}", candidate.display()))?;

            return Ok((raw, dir));
        }

        if !dir.pop() {
            anyhow::bail!(
                "No {} found in current directory or any parent directory",
                CONFIG_FILENAME
            );
        }
    }
}

/// Resolves raw config into fully resolved config with absolute paths.
fn resolve(raw: RawConfig, base_dir: &Path) -> Config {
    let settings = Settings {
        prefix: raw
            .settings
            .as_ref()
            .and_then(|s| s.prefix.clone())
            .unwrap_or_else(|| "ds".to_string()),
        output: raw
            .settings
            .as_ref()
            .and_then(|s| s.output.as_ref().map(|p| base_dir.join(p))),
    };

    let mut domains = HashMap::new();

    // Handle new format: domains section
    if let Some(raw_domains) = raw.domains {
        for (name, raw_domain) in raw_domains {
            let domain = resolve_domain(&name, raw_domain, base_dir, &settings);
            domains.insert(name, domain);
        }
    }

    // Handle legacy format: typo section
    if let Some(legacy) = raw.typo {
        let domain = resolve_legacy_typo(legacy, base_dir, &settings);
        domains.insert("typography".to_string(), domain);
    }

    Config {
        base_dir: base_dir.to_path_buf(),
        settings,
        domains,
    }
}

fn resolve_domain(
    name: &str,
    raw: RawDomain,
    base_dir: &Path,
    _settings: &Settings,
) -> DomainConfig {
    let source_type = match raw.source.source_type.as_str() {
        "figma" => SourceType::Figma,
        _ => SourceType::Yaml,
    };

    DomainConfig {
        source: SourceConfig {
            source_type,
            config: base_dir.join(&raw.source.config),
            scales: raw.source.scales.map(|p| base_dir.join(p)),
            breakpoints: raw.source.breakpoints.map(|p| base_dir.join(p)),
        },
        output: OutputConfig {
            directory: base_dir.join(&raw.output.directory),
            filename: raw.output.filename.unwrap_or_else(|| "tokens".to_string()),
            formats: raw
                .output
                .formats
                .unwrap_or_else(|| vec!["css".to_string()]),
        },
        naming: NamingConfig {
            static_pattern: raw.naming.as_ref().and_then(|n| n.static_pattern.clone()),
            working_pattern: raw.naming.as_ref().and_then(|n| n.working.clone()),
        },
        subject: raw.subject.unwrap_or_else(|| infer_subject(name)),
    }
}

fn resolve_legacy_typo(
    legacy: RawLegacyTypo,
    base_dir: &Path,
    _settings: &Settings,
) -> DomainConfig {
    DomainConfig {
        source: SourceConfig {
            source_type: SourceType::Yaml,
            config: legacy
                .config
                .map(|p| base_dir.join(p))
                .unwrap_or_else(|| base_dir.join("typography.yaml")),
            scales: legacy.scales.map(|p| base_dir.join(p)),
            breakpoints: legacy.breakpoints.map(|p| base_dir.join(p)),
        },
        output: OutputConfig {
            directory: legacy
                .output
                .map(|p| base_dir.join(p))
                .unwrap_or_else(|| base_dir.join("build")),
            filename: legacy.filename.unwrap_or_else(|| "tokens".to_string()),
            formats: vec!["css".to_string()],
        },
        naming: NamingConfig {
            static_pattern: legacy
                .naming
                .as_ref()
                .and_then(|n| n.static_pattern.clone()),
            working_pattern: legacy.naming.as_ref().and_then(|n| n.working.clone()),
        },
        subject: legacy.subject.unwrap_or_else(|| "type".to_string()),
    }
}

/// Infers the subject name from domain name.
fn infer_subject(domain_name: &str) -> String {
    match domain_name {
        "typography" => "type".to_string(),
        "colors" | "colour" | "color" => "color".to_string(),
        "spacing" => "space".to_string(),
        _ => domain_name.to_string(),
    }
}

impl Config {
    /// Gets a domain by name.
    #[allow(dead_code)]
    pub fn get_domain(&self, name: &str) -> Option<&DomainConfig> {
        self.domains.get(name)
    }

    /// Returns all domain names.
    pub fn domain_names(&self) -> Vec<&str> {
        self.domains.keys().map(|s| s.as_str()).collect()
    }

    /// Checks if a domain exists.
    #[allow(dead_code)]
    pub fn has_domain(&self, name: &str) -> bool {
        self.domains.contains_key(name)
    }
}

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
//! version: 1
//!
//! settings:
//!   prefix: "ds"
//!
//! domains:
//!   typography:
//!     source:
//!       type: file
//!       config: ./tokens/typography.tokens.yaml
//!       scales: ./tokens/scales.yaml
//!       breakpoints: ./tokens/breakpoints.yaml
//!     output:
//!       directory: typography
//!       filename: tokens
//!       formats: [css, scss, js, json]
//!       paths:
//!         css: ./src/styles/tokens.css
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
const CURRENT_CONFIG_VERSION: u32 = 1;

/// Raw config as deserialized from YAML (before path resolution).
#[derive(Debug, Deserialize)]
struct RawConfig {
    version: Option<u32>,

    #[serde(rename = "$schema")]
    #[allow(dead_code)]
    schema: Option<String>,

    settings: Option<RawSettings>,
    domains: Option<HashMap<String, RawDomain>>,
}

#[derive(Debug, Deserialize)]
struct RawSettings {
    prefix: Option<String>,
    output: Option<PathBuf>,
    viewport_order: Option<Vec<String>>,
    viewport_aliases: Option<HashMap<String, String>>,
}

#[derive(Debug, Deserialize)]
struct RawDomain {
    generate: Option<RawGenerate>,
    source: RawSource,
    output: RawOutput,
    naming: Option<RawNaming>,
    subject: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawGenerate {
    strategy: String,
    scale: String,
    base: RawBase,
    steps: HashMap<String, f64>,
    font_family: Option<Vec<String>>,
    viewports: Option<Vec<String>>,
    responsive: Option<HashMap<String, f64>>,
    breakpoints: Option<HashMap<String, String>>,
}

#[derive(Debug, Deserialize)]
struct RawBase {
    value: f64,
    unit: String,
}

#[derive(Debug, Deserialize)]
struct RawSource {
    #[serde(rename = "type")]
    source_type: String,
    config: Option<PathBuf>,
    scales: Option<PathBuf>,
    breakpoints: Option<PathBuf>,
    overrides: Option<Vec<PathBuf>>,
    resolver: Option<PathBuf>,
    viewport_modifier: Option<String>,
    figma: Option<RawFigmaSource>,
}

#[derive(Debug, Deserialize)]
struct RawFigmaSource {
    file_key: Option<String>,
    pat_env: Option<String>,
    #[serde(default)]
    collections: Vec<String>,
    #[serde(default)]
    scope_filter: Vec<String>,
    #[serde(default)]
    mode_map: HashMap<String, String>,
    #[serde(default)]
    published_only: bool,
    /// Optional canonical mode/theme name (e.g. "light"/"dark") to select for
    /// this domain. When omitted, the collection default mode is used.
    mode: Option<String>,
    /// Optional Figma REST API base URL override (proxy/enterprise endpoint
    /// or test server). Defaults to the public Figma API when omitted.
    base_url: Option<String>,

    // ─── Phase 9: agnostic collection discovery ──────────────────────────────
    /// Single collection name to discover (e.g. "Typography"). Mutually
    /// usable with `collections`; `collection` is a singular convenience
    /// alias that is appended to `collections` during resolution.
    collection: Option<String>,
    /// Explicit scope → domain-type mappings for the domain.
    /// Each entry maps a Figma variable scope (e.g. "FONT_SIZE") to an Artx
    /// DTCG domain type (e.g. "fontSize").  When omitted, the Phase 1–6
    /// scope-driven defaults apply.
    #[serde(default)]
    types: Vec<RawFigmaTypeMapping>,
    /// Name of the Figma collection that holds breakpoint/viewport values
    /// (e.g. "Breakpoints"). When set, variables in this domain are linked
    /// to breakpoint dimensions and emitted as responsive tokens.
    breakpoints_from: Option<String>,
    /// Hint for the renderer layer: "breakpoint" (default when
    /// `breakpoints_from` is set) or "viewport". Currently informational;
    /// future renderers may vary output shape based on this flag.
    responsive_mode: Option<String>,
}

/// Raw `types` entry in the Figma source block — maps a Figma variable scope
/// to an Artx DTCG domain type.
#[derive(Debug, Deserialize, Clone)]
pub struct RawFigmaTypeMapping {
    /// Figma variable scope (e.g. "FONT_SIZE", "GAP", "CORNER_RADIUS").
    pub scope: String,
    /// Target Artx/DTCG domain type (e.g. "fontSize", "spacing", "viewport").
    pub domain_type: String,
}

#[derive(Debug, Deserialize)]
struct RawOutput {
    directory: PathBuf,
    filename: Option<String>,
    formats: Option<Vec<String>>,
    paths: Option<HashMap<String, PathBuf>>,
}

#[derive(Debug, Deserialize)]
struct RawNaming {
    #[serde(rename = "static")]
    static_pattern: Option<String>,
    working: Option<String>,
}

/// Fully resolved configuration with absolute paths.
#[derive(Debug, Clone)]
pub struct Config {
    /// Base directory containing artx.config.yaml
    #[allow(dead_code)]
    pub base_dir: PathBuf,

    /// Config schema version (0 for legacy configs).
    #[allow(dead_code)]
    pub version: u32,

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
    pub viewport_order: Vec<String>,
    pub viewport_aliases: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct DomainConfig {
    pub generate: Option<GenerateConfig>,
    pub source: SourceConfig,
    pub output: OutputConfig,
    pub naming: NamingConfig,
    pub subject: String,
}

/// Configuration for token generation (optional — only for scale-based domains).
#[derive(Debug, Clone)]
pub struct GenerateConfig {
    /// Generation strategy (currently only "scale")
    pub strategy: String,
    /// Scale preset name (e.g., "major-third") or numeric ratio
    pub scale: String,
    /// Base font size value
    pub base_value: f64,
    /// Base font size unit
    pub base_unit: String,
    /// Named steps to generate: name → step number
    pub steps: HashMap<String, f64>,
    /// Font family (optional)
    pub font_family: Option<Vec<String>>,
    /// Viewport names (ordered)
    pub viewports: Option<Vec<String>>,
    /// Responsive multipliers per viewport
    pub responsive: Option<HashMap<String, f64>>,
    /// Breakpoint values per viewport (e.g., "md" → "768px")
    pub breakpoints: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone)]
pub struct SourceConfig {
    pub source_type: SourceType,
    pub config: Option<PathBuf>,
    pub scales: Option<PathBuf>,
    pub breakpoints: Option<PathBuf>,
    pub overrides: Vec<PathBuf>,
    /// DTCG resolver document (file/mode-based responsive composition).
    pub resolver: Option<PathBuf>,
    /// Name of the resolver modifier whose contexts are the viewport axis.
    pub viewport_modifier: String,
    /// Figma-specific source settings (present only when `source_type` is `Figma`).
    pub figma: Option<FigmaSourceConfig>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceType {
    File, // Uses artx-parser (auto-detects JSON/YAML)
    Figma,
}

/// Resolved Figma source settings for a domain.
#[derive(Debug, Clone)]
pub struct FigmaSourceConfig {
    /// Figma file key (from the file URL).
    pub file_key: String,
    /// Name of the environment variable holding the Figma PAT.
    pub pat_env: String,
    /// Optional allow-list of variable collection names; empty means all.
    pub collections: Vec<String>,
    /// Optional allow-list of Figma variable scopes; empty means all.
    pub scope_filter: Vec<String>,
    /// Raw Figma mode name -> canonical mode name (e.g. "Mode 1" -> "light").
    pub mode_map: HashMap<String, String>,
    /// Whether to fetch the `variables/published` endpoint instead of `variables/local`.
    pub published_only: bool,
    /// Canonical mode/theme to select for this domain (e.g. "light"). When
    /// `None`, each variable's collection default mode is used.
    pub mode: Option<String>,
    /// Figma REST API base URL override; empty means the public Figma API
    /// default (see `artx_adapter_tokens_figma::client::DEFAULT_BASE_URL`).
    pub base_url: String,

    // ─── Phase 9: agnostic collection discovery ──────────────────────────────
    /// Explicit scope → domain-type mappings. When non-empty, only variables
    /// matching one of these scopes are emitted and they are assigned the
    /// given domain type. Empty means use Phase 1–6 scope defaults.
    pub types: Vec<FigmaTypeMapping>,
    /// Name of the collection that supplies breakpoint/viewport values.
    /// When set, responsive variable extraction is enabled for this domain.
    pub breakpoints_from: Option<String>,
    /// Renderer hint: "breakpoint" or "viewport". Defaults to "breakpoint"
    /// when `breakpoints_from` is set.
    pub responsive_mode: Option<String>,
}

/// Resolved scope → domain-type mapping entry (Phase 9).
#[derive(Debug, Clone)]
pub struct FigmaTypeMapping {
    pub scope: String,
    pub domain_type: String,
}

impl FigmaSourceConfig {
    /// Builds the `FigmaSourceOptions` for the Figma adapter from this config.
    ///
    /// Shared by the `build` (ingest) and `validate` commands so both construct
    /// identical adapter options from the same config.
    pub fn to_source_options(&self) -> artx_adapter_tokens_figma::FigmaSourceOptions {
        artx_adapter_tokens_figma::FigmaSourceOptions {
            collections: self.collections.clone(),
            scope_filter: self.scope_filter.clone(),
            mode_map: self.mode_map.clone(),
            published_only: self.published_only,
            base_url: self.base_url.clone(),
            types: self
                .types
                .iter()
                .map(|t| artx_adapter_tokens_figma::FigmaTypeMappingOption {
                    scope: t.scope.clone(),
                    domain_type: t.domain_type.clone(),
                })
                .collect(),
            breakpoints_from: self.breakpoints_from.clone(),
            responsive_mode: self.responsive_mode.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct OutputConfig {
    pub directory: PathBuf,
    pub filename: String,
    pub formats: Vec<String>,
    pub paths: HashMap<String, PathBuf>,
}

#[derive(Debug, Clone)]
pub struct NamingConfig {
    pub static_pattern: Option<String>,
    pub working_pattern: Option<String>,
}

/// Locates and loads the configuration file.
///
/// Searches from the current directory upward for `artx.config.yaml`.
pub fn load() -> Result<Config> {
    let (raw, base_dir) = find_and_parse()?;
    resolve(raw, &base_dir)
}

/// Loads config from a specific path.
#[allow(dead_code)]
pub fn load_from(path: &Path) -> Result<Config> {
    let contents = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read config: {}", path.display()))?;

    let raw: RawConfig = serde_yaml::from_str(&contents)
        .with_context(|| format!("Failed to parse config: {}", path.display()))?;

    let base_dir = path.parent().unwrap_or(Path::new(".")).to_path_buf();
    resolve(raw, &base_dir)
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
fn resolve(raw: RawConfig, base_dir: &Path) -> Result<Config> {
    let version = raw.version.unwrap_or(0);
    if version > CURRENT_CONFIG_VERSION {
        anyhow::bail!(
            "Unsupported config version {}. Supported versions: 0..={}",
            version,
            CURRENT_CONFIG_VERSION
        );
    }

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
        viewport_order: raw
            .settings
            .as_ref()
            .and_then(|s| s.viewport_order.clone())
            .unwrap_or_default(),
        viewport_aliases: raw
            .settings
            .as_ref()
            .and_then(|s| s.viewport_aliases.clone())
            .unwrap_or_default(),
    };

    let mut domains = HashMap::new();

    // Handle new format: domains section
    if let Some(raw_domains) = raw.domains {
        for (name, raw_domain) in raw_domains {
            let domain = resolve_domain(&name, raw_domain, base_dir, &settings)?;
            domains.insert(name, domain);
        }
    }

    Ok(Config {
        base_dir: base_dir.to_path_buf(),
        version,
        settings,
        domains,
    })
}

fn resolve_domain(
    name: &str,
    raw: RawDomain,
    base_dir: &Path,
    settings: &Settings,
) -> Result<DomainConfig> {
    let source_type = match raw.source.source_type.as_str() {
        "figma" => SourceType::Figma,
        _ => SourceType::File,
    };

    let figma = match (source_type, raw.source.figma) {
        (SourceType::Figma, Some(raw_figma)) => {
            let file_key = raw_figma.file_key.ok_or_else(|| {
                anyhow::anyhow!(
                    "Domain '{}': source.figma.file_key is required for figma sources",
                    name
                )
            })?;
            let pat_env = raw_figma.pat_env.ok_or_else(|| {
                anyhow::anyhow!(
                    "Domain '{}': source.figma.pat_env is required for figma sources",
                    name
                )
            })?;
            Some(FigmaSourceConfig {
                file_key,
                pat_env,
                collections: {
                    // Phase 9: singular `collection` is an alias for `collections`
                    let mut cols = raw_figma.collections;
                    if let Some(c) = raw_figma.collection {
                        if !cols.contains(&c) {
                            cols.push(c);
                        }
                    }
                    cols
                },
                scope_filter: raw_figma.scope_filter,
                mode_map: raw_figma.mode_map,
                published_only: raw_figma.published_only,
                mode: raw_figma.mode,
                base_url: raw_figma.base_url.unwrap_or_default(),
                types: raw_figma
                    .types
                    .into_iter()
                    .map(|t| FigmaTypeMapping {
                        scope: t.scope,
                        domain_type: t.domain_type,
                    })
                    .collect(),
                breakpoints_from: raw_figma.breakpoints_from,
                responsive_mode: raw_figma.responsive_mode,
            })
        }
        (SourceType::Figma, None) => {
            anyhow::bail!(
                "Domain '{}': source.type is 'figma' but source.figma config block is missing",
                name
            );
        }
        (SourceType::File, _) => None,
    };

    let generate = raw.generate.map(|g| GenerateConfig {
        strategy: g.strategy,
        scale: g.scale,
        base_value: g.base.value,
        base_unit: g.base.unit,
        steps: g.steps,
        font_family: g.font_family,
        viewports: g.viewports,
        responsive: g.responsive,
        breakpoints: g.breakpoints,
    });

    Ok(DomainConfig {
        generate,
        // Domain output directories are resolved relative to the shared output root
        // when one is configured; otherwise they fall back to the config file's base.
        source: SourceConfig {
            source_type,
            config: raw.source.config.map(|p| base_dir.join(p)),
            scales: raw.source.scales.map(|p| base_dir.join(p)),
            breakpoints: raw.source.breakpoints.map(|p| base_dir.join(p)),
            overrides: raw
                .source
                .overrides
                .unwrap_or_default()
                .into_iter()
                .map(|p| base_dir.join(p))
                .collect(),
            resolver: raw.source.resolver.map(|p| base_dir.join(p)),
            viewport_modifier: raw
                .source
                .viewport_modifier
                .unwrap_or_else(|| "viewport".to_string()),
            figma,
        },
        output: OutputConfig {
            directory: if raw.output.directory.is_absolute() {
                raw.output.directory
            } else {
                let output_root = settings
                    .output
                    .as_ref()
                    .cloned()
                    .unwrap_or_else(|| base_dir.to_path_buf());
                output_root.join(raw.output.directory)
            },
            filename: raw.output.filename.unwrap_or_else(|| "tokens".to_string()),
            formats: raw
                .output
                .formats
                .unwrap_or_else(|| vec!["css".to_string()]),
            paths: raw
                .output
                .paths
                .unwrap_or_default()
                .into_iter()
                .map(|(format, path)| (format, base_dir.join(path)))
                .collect(),
        },
        naming: NamingConfig {
            static_pattern: raw.naming.as_ref().and_then(|n| n.static_pattern.clone()),
            working_pattern: raw.naming.as_ref().and_then(|n| n.working.clone()),
        },
        subject: raw.subject.unwrap_or_else(|| infer_subject(name)),
    })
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

impl OutputConfig {
    /// Resolves the output path for a given format.
    pub fn output_path_for(&self, format: &str, output_subdir: &str, extension: &str) -> PathBuf {
        self.paths.get(format).cloned().unwrap_or_else(|| {
            self.directory
                .join(output_subdir)
                .join(format!("{}.{}", self.filename, extension))
        })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_output_paths_and_version() {
        let raw: RawConfig = serde_yaml::from_str(
            r#"
version: 1
settings:
  prefix: ds
  output: ./build
  viewport_order: [xs, sm, md]
  viewport_aliases:
    xs: bp-xs
    sm: bp-sm
domains:
  typography:
    source:
      type: file
      config: ./tokens/typography.tokens.yaml
      overrides:
        - ./tokens/typography.desktop.tokens.yaml
        - ./tokens/typography.wide.tokens.yaml
    output:
      directory: typography
      filename: tokens
      formats: [css, json]
      paths:
        css: ./src/styles/tokens.css
    subject: type
"#,
        )
        .expect("config should parse");

        let config = resolve(raw, Path::new("/repo")).expect("config should resolve");
        assert_eq!(config.version, 1);
        assert_eq!(config.settings.viewport_order, vec!["xs", "sm", "md"]);
        assert_eq!(
            config
                .settings
                .viewport_aliases
                .get("xs")
                .map(String::as_str),
            Some("bp-xs")
        );

        let domain = config.domains.get("typography").expect("domain exists");
        assert_eq!(
            domain.output.paths.get("css").map(PathBuf::as_path),
            Some(Path::new("/repo/src/styles/tokens.css"))
        );
        assert_eq!(domain.output.paths.get("json").map(PathBuf::as_path), None);

        assert_eq!(
            domain.output.output_path_for("css", "css", "css"),
            PathBuf::from("/repo/src/styles/tokens.css")
        );
        assert_eq!(
            domain.output.output_path_for("json", "json", "json"),
            PathBuf::from("/repo/build/typography/json/tokens.json")
        );
        assert_eq!(
            domain.output.directory,
            PathBuf::from("/repo/build/typography")
        );
        assert_eq!(
            domain.source.overrides,
            vec![
                PathBuf::from("/repo/tokens/typography.desktop.tokens.yaml"),
                PathBuf::from("/repo/tokens/typography.wide.tokens.yaml"),
            ]
        );
    }

    #[test]
    fn rejects_unsupported_config_versions() {
        let raw: RawConfig = serde_yaml::from_str(
            r#"
version: 2
domains: {}
"#,
        )
        .expect("config should parse");

        let error = resolve(raw, Path::new("/repo")).expect_err("version 2 should be rejected");
        assert!(error.to_string().contains("Unsupported config version 2"));
    }

    #[test]
    fn resolves_figma_source_config_with_base_url_override() {
        let raw: RawConfig = serde_yaml::from_str(
            r#"
version: 1
domains:
  colors:
    source:
      type: figma
      figma:
        file_key: "abc123"
        pat_env: "FIGMA_PAT"
        base_url: "https://figma.internal.example.com/v1/"
        mode: dark
    output:
      directory: colors
      formats: [css]
"#,
        )
        .expect("config should parse");

        let config = resolve(raw, Path::new("/repo")).expect("config should resolve");
        let domain = config.domains.get("colors").expect("domain exists");
        assert_eq!(domain.source.source_type, SourceType::Figma);
        let figma = domain.source.figma.as_ref().expect("figma config present");
        assert_eq!(figma.file_key, "abc123");
        assert_eq!(figma.pat_env, "FIGMA_PAT");
        assert_eq!(figma.base_url, "https://figma.internal.example.com/v1/");
        assert_eq!(figma.mode.as_deref(), Some("dark"));
    }

    #[test]
    fn figma_source_defaults_base_url_to_empty_when_omitted() {
        let raw: RawConfig = serde_yaml::from_str(
            r#"
version: 1
domains:
  colors:
    source:
      type: figma
      figma:
        file_key: "abc123"
        pat_env: "FIGMA_PAT"
    output:
      directory: colors
      formats: [css]
"#,
        )
        .expect("config should parse");

        let config = resolve(raw, Path::new("/repo")).expect("config should resolve");
        let figma = config.domains["colors"]
            .source
            .figma
            .as_ref()
            .expect("figma config present");
        assert_eq!(figma.base_url, "");
    }

    #[test]
    fn figma_source_missing_required_fields_fails_with_actionable_error() {
        let raw: RawConfig = serde_yaml::from_str(
            r#"
version: 1
domains:
  colors:
    source:
      type: figma
      figma:
        pat_env: "FIGMA_PAT"
    output:
      directory: colors
      formats: [css]
"#,
        )
        .expect("config should parse");

        let error = resolve(raw, Path::new("/repo")).expect_err("missing file_key should fail");
        assert!(error.to_string().contains("source.figma.file_key"));
    }

    #[test]
    fn phase9_collection_and_types_parse_correctly() {
        let raw: RawConfig = serde_yaml::from_str(
            r#"
version: 1
domains:
  typography:
    source:
      type: figma
      figma:
        file_key: "abc123"
        pat_env: "FIGMA_PAT"
        collection: "Typography"
        types:
          - scope: "FONT_SIZE"
            domain_type: "fontSize"
          - scope: "LINE_HEIGHT"
            domain_type: "dimension"
        breakpoints_from: "Breakpoints"
        responsive_mode: "breakpoint"
    output:
      directory: typography
      formats: [css]
"#,
        )
        .expect("config should parse");

        let config = resolve(raw, Path::new("/repo")).expect("config should resolve");
        let figma = config.domains["typography"]
            .source
            .figma
            .as_ref()
            .expect("figma config present");

        // `collection` singular is merged into `collections`
        assert_eq!(figma.collections, vec!["Typography"]);
        assert_eq!(figma.types.len(), 2);
        assert_eq!(figma.types[0].scope, "FONT_SIZE");
        assert_eq!(figma.types[0].domain_type, "fontSize");
        assert_eq!(figma.types[1].scope, "LINE_HEIGHT");
        assert_eq!(figma.types[1].domain_type, "dimension");
        assert_eq!(figma.breakpoints_from.as_deref(), Some("Breakpoints"));
        assert_eq!(figma.responsive_mode.as_deref(), Some("breakpoint"));
    }

    #[test]
    fn phase9_backward_compatible_with_phase1_6_config() {
        let raw: RawConfig = serde_yaml::from_str(
            r#"
version: 1
domains:
  colors:
    source:
      type: figma
      figma:
        file_key: "xyz"
        pat_env: "FIGMA_PAT"
        collections: ["Color Semantic"]
        scope_filter: ["COLOR"]
        mode_map:
          "Mode 1": "light"
        mode: "light"
    output:
      directory: colors
      formats: [css]
"#,
        )
        .expect("config should parse");

        let config = resolve(raw, Path::new("/repo")).expect("config should resolve");
        let figma = config.domains["colors"]
            .source
            .figma
            .as_ref()
            .expect("figma config present");

        assert_eq!(figma.collections, vec!["Color Semantic"]);
        assert_eq!(figma.scope_filter, vec!["COLOR"]);
        assert_eq!(figma.mode.as_deref(), Some("light"));
        // Phase 9 fields default to empty/None
        assert!(figma.types.is_empty());
        assert!(figma.breakpoints_from.is_none());
        assert!(figma.responsive_mode.is_none());
    }
}

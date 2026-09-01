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
//!   viewports:               # optional naming-agnostic responsive axis (ordered small → large)
//!     - names: [vps]         # stop 0 = base — rendered as :root, never a media query
//!     - names: [vpxs, xs]    # first name = canonical output label; any listed name resolves here
//!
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

use anyhow::{bail, Context, Result};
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
    viewport_aliases: Option<HashMap<String, String>>,
    /// Naming-agnostic responsive axis (ordered small → large).
    viewports: Option<Vec<RawViewport>>,
    /// Project-wide breakpoints definition file (relative to the config
    /// base). When set, it is the single source of truth for breakpoint names
    /// and pixel thresholds shared by every domain — even domains sourced from
    /// Figma derive their responsive axis from this, not from per-domain tokens.
    breakpoints: Option<PathBuf>,
}

/// Raw form of one stop on the responsive axis (`settings.viewports`).
#[derive(Debug, Clone, Deserialize)]
struct RawViewport {
    names: Vec<String>,
    min_width: Option<String>,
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
    /// Figma REST API base URL override (proxy/enterprise endpoint
    /// or test server). Defaults to the public Figma API when omitted.
    base_url: Option<String>,

    // ─── Phase 9: agnostic collection discovery ──────────────────────────────
    /// Single collection name to discover (e.g. "Typography"). Mutually
    /// usable with `collections`; `collection` is a singular convenience
    /// alias that is appended to `collections` during resolution.
    collection: Option<String>,
    /// Explicit type mappings for the domain. Each entry maps a Figma variable
    /// scope (e.g. "FONT_SIZE") and/or a normalized-path name pattern
    /// (e.g. `*font-size`) to an Artx DTCG domain type (e.g. "fontSize").
    /// When omitted, the Phase 1–6 scope-driven defaults apply.
    #[serde(default)]
    types: Vec<RawFigmaTypeMapping>,
    /// Directory (relative to the config base) where the Figma adapter's
    /// normalized DTCG schema files are written before the file/resolver
    /// ingest path reads them back. Defaults to `src/tokens/<domain>/`
    /// when omitted.
    tokens_dir: Option<String>,
}

/// Raw `types` entry in the Figma source block — maps a Figma variable scope
/// and/or normalized-path name pattern to an Artx DTCG domain type.
#[derive(Debug, Deserialize, Clone)]
pub struct RawFigmaTypeMapping {
    /// Figma variable scope (e.g. "FONT_SIZE", "GAP", "CORNER_RADIUS").
    /// Optional when `name` is given (name patterns are the discriminator for
    /// `ALL_SCOPES` variables).
    pub scope: Option<String>,
    /// Normalized-path tail pattern (e.g. `*font-size`): dot-separated
    /// segments, `*` matches any single segment. See
    /// `artx_adapter_tokens_figma::transform::FigmaTypeMapping`.
    pub name: Option<String>,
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
    /// Naming-agnostic responsive axis (ordered small → large).
    /// An empty scale means "no axis declared" — legacy contract-derived behavior.
    pub viewports: ViewportScale,
    pub viewport_aliases: HashMap<String, String>,
    /// Project-wide breakpoints token file (absolute path). The breakpoint
    /// contract for projects without a `breakpoints` domain (a declared
    /// domain's registry takes precedence — see `viewport::load_breakpoints`);
    /// drives every domain's responsive axis.
    pub breakpoints: Option<std::path::PathBuf>,
}

/// One stop on the canonical responsive axis.
#[derive(Debug, Clone)]
pub struct Viewport {
    /// Every name that maps to this stop (Figma mode label, resolver context
    /// key, or breakpoint variable name). The first is the canonical label that
    /// gets emitted into outputs.
    pub names: Vec<String>,
    /// Optional explicit threshold (e.g. `"576px"`). A value resolvable from the
    /// breakpoint contract wins; this literal only fills stops ≥ 1 when no source
    /// supplies a value for the stop.
    pub min_width: Option<String>,
}

/// The project's canonical responsive axis — an ordered list of stops, smallest
/// → largest (stop 0 = the base). Position is identity; names are aliases, so
/// sources may use any designer's vocabulary (`sm/md/…` vs `vpxs/vpsm/…`).
/// An empty scale means "no axis declared" and preserves the legacy
/// contract-derived behavior. See
/// `docs-developer/src/content/docs/architecture/viewport-model.mdx`.
#[derive(Debug, Clone, Default)]
pub struct ViewportScale {
    pub stops: Vec<Viewport>,
}

impl ViewportScale {
    /// Resolves a known name (from any source vocabulary) to its stop index.
    pub fn resolve(&self, name: &str) -> Option<usize> {
        self.stops
            .iter()
            .position(|stop| stop.names.iter().any(|candidate| candidate == name))
    }

    pub fn len(&self) -> usize {
        self.stops.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stops.is_empty()
    }

    /// The canonical (emitted) label of a stop: its first listed name.
    pub fn canonical(&self, index: usize) -> &str {
        &self.stops[index].names[0]
    }

    /// All canonical labels in declared (mobile-first) order.
    pub fn labels(&self) -> Vec<String> {
        self.stops
            .iter()
            .map(|stop| stop.names[0].clone())
            .collect()
    }

    /// Validates raw stops: each stop needs ≥ 1 name; a name may be claimed by
    /// at most one stop (a duplicate would make resolution ambiguous).
    fn from_raw(stops: Vec<RawViewport>) -> Result<Self> {
        let mut seen: HashMap<String, usize> = HashMap::new();
        for (index, stop) in stops.iter().enumerate() {
            if stop.names.is_empty() {
                bail!(
                    "settings.viewports[{}]: every stop needs at least one name",
                    index
                );
            }
            for name in &stop.names {
                if let Some(other) = seen.get(name).copied() {
                    bail!(
                        "settings.viewports: name '{}' is claimed by both stop {} and stop {} — a name must map to exactly one stop",
                        name, other, index
                    );
                } else {
                    seen.insert(name.clone(), index);
                }
            }
        }
        Ok(Self {
            stops: stops
                .into_iter()
                .map(|raw| Viewport {
                    names: raw.names,
                    min_width: raw.min_width,
                })
                .collect(),
        })
    }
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

    // ─── Phase 9: agnostic collection discovery ──────────────────────
    /// Explicit type mappings (scope and/or path-name pattern → domain type).
    /// When non-empty, only variables matching one of these entries are
    /// emitted and they are assigned the given domain type. Empty means use
    /// Phase 1–6 scope defaults.
    pub types: Vec<FigmaTypeMapping>,
    /// Absolute directory where the Figma adapter's normalized DTCG schema
    /// files are written before the file/resolver ingest path reads them.
    /// Pre-resolved from the config base in `resolve_domain`.
    pub tokens_dir: std::path::PathBuf,
}

/// Resolved type-mapping entry (Phase 9). See
/// `artx_adapter_tokens_figma::transform::FigmaTypeMapping` for semantics.
#[derive(Debug, Clone)]
pub struct FigmaTypeMapping {
    pub scope: Option<String>,
    pub name: Option<String>,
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
                .map(|t| artx_adapter_tokens_figma::transform::FigmaTypeMapping {
                    scope: t.scope.clone(),
                    name: t.name.clone(),
                    domain_type: t.domain_type.clone(),
                })
                .collect(),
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
        viewport_aliases: raw
            .settings
            .as_ref()
            .and_then(|s| s.viewport_aliases.clone())
            .unwrap_or_default(),
        viewports: ViewportScale::from_raw(
            raw.settings
                .as_ref()
                .and_then(|s| s.viewports.clone())
                .unwrap_or_default(),
        )?,
        // Project-wide breakpoints file (relative → absolute). The contract
        // fallback when no `breakpoints` domain is declared; see
        // `viewport::load_breakpoints`.
        breakpoints: raw
            .settings
            .as_ref()
            .and_then(|s| s.breakpoints.as_ref().map(|p| base_dir.join(p))),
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
                        name: t.name,
                        domain_type: t.domain_type,
                    })
                    .collect(),
                // Default `tokens_dir` to `src/tokens/<domain>/` (mirrors the
                // hand-authored DTCG examples); absolute values are used as-is.
                tokens_dir: raw_figma
                    .tokens_dir
                    .map(|p| base_dir.join(p))
                    .unwrap_or_else(|| base_dir.join("src").join("tokens").join(name)),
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
  viewports:
    - names: [xs]
    - names: [sm, bp-sm]
    - names: [md]
      min_width: "768px"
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
        // The axis: declared order (position = identity) and canonical labels.
        assert_eq!(config.settings.viewports.labels(), vec!["xs", "sm", "md"]);
        assert_eq!(config.settings.viewports.resolve("bp-sm"), Some(1));
        assert_eq!(config.settings.viewports.resolve("md"), Some(2));
        assert_eq!(config.settings.viewports.resolve("nope"), None);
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
    fn viewport_scale_rejects_duplicate_names() {
        let raw: RawConfig = serde_yaml::from_str(
            r#"
settings:
  viewports:
    - names: [sm]
    - names: [md, sm]
domains: {}
"#,
        )
        .expect("config should parse");

        let err = resolve(raw, Path::new("/repo")).expect_err("duplicate name must fail");
        let message = err.to_string();
        assert!(message.contains("'sm'"), "unexpected error: {message}");
        assert!(message.contains("stop 0"), "unexpected error: {message}");
        assert!(message.contains("stop 1"), "unexpected error: {message}");
    }

    #[test]
    fn viewport_scale_requires_at_least_one_name() {
        let raw: RawConfig =
            serde_yaml::from_str("settings:\n  viewports:\n    - names: []\ndomains: {}\n")
                .expect("config should parse");

        let err = resolve(raw, Path::new("/repo")).expect_err("empty stop must fail");
        assert!(
            err.to_string().contains("at least one name"),
            "unexpected error: {err}"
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
        assert_eq!(figma.types[0].scope.as_deref(), Some("FONT_SIZE"));
        assert_eq!(figma.types[0].domain_type, "fontSize");
        assert_eq!(figma.types[1].scope.as_deref(), Some("LINE_HEIGHT"));
        assert_eq!(figma.types[1].domain_type, "dimension");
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
        // Phase 9 fields default to empty
        assert!(figma.types.is_empty());
    }
}

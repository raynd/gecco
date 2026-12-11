//! Resolved inputs for the token engine. The caller chooses how to load them.
pub use application_tokens::output::OutputPlan as OutputConfig;
pub use domain_tokens::scale::preset::GenerateConfig;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct DomainConfig {
    pub generate: Option<GenerateConfig>,
    pub source: SourceConfig,
    pub output: OutputConfig,
    pub naming: NamingConfig,
    pub subject: String,
}

#[derive(Debug, Clone)]
pub struct SourceConfig {
    pub source_type: SourceType,
    pub config: Option<PathBuf>,
    pub scales: Option<PathBuf>,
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
    File, // Uses gecco-parser (auto-detects JSON/YAML)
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
    /// Whether to fetch the `variables/published` endpoint instead of `variables/local`.
    pub published_only: bool,
    /// Canonical mode/theme to select for this domain (e.g. "light"). When
    /// `None`, each variable's collection default mode is used.
    pub mode: Option<String>,
    /// Figma REST API base URL override; empty means the public Figma API
    /// default (see `adapter_tokens_figma::client::DEFAULT_BASE_URL`).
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
/// `adapter_tokens_figma::transform::FigmaTypeMapping` for semantics.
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
    pub(crate) fn to_source_options(&self) -> adapter_tokens_figma::FigmaSourceOptions {
        adapter_tokens_figma::FigmaSourceOptions {
            collections: self.collections.clone(),
            scope_filter: self.scope_filter.clone(),
            published_only: self.published_only,
            base_url: self.base_url.clone(),
            types: self
                .types
                .iter()
                .map(|t| adapter_tokens_figma::transform::FigmaTypeMapping {
                    scope: t.scope.clone(),
                    name: t.name.clone(),
                    domain_type: t.domain_type.clone(),
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct NamingConfig {
    pub static_pattern: Option<String>,
    pub working_pattern: Option<String>,
}

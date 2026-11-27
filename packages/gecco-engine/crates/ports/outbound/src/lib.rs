//! Outbound adapter contracts.
//!
//! These traits define how the system emits data to the outside world.

pub mod dtcg;

use anyhow::Result;
use domain_components::{CompiledComponent, TargetProfile};
use domain_tokens::{ProcessedTokens, TokenNaming, TokenRegistry};
use std::collections::HashMap;
use std::path::Path;

/// Context passed to renderers alongside computed tokens.
#[derive(Debug, Clone)]
pub struct RenderContext {
    pub prefix: String,
    pub subject: String,
    pub viewports: Vec<String>,
    pub viewport_widths: HashMap<String, String>,
}

/// Outbound port for rendering computed tokens.
pub trait TokenRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String>;

    fn extension(&self) -> &str;
    fn output_subdir(&self) -> &str;

    /// Auxiliary files written into the same directory as this renderer's
    /// primary output (e.g. a JSON schema for offline editor validation).
    /// Returns `(filename, content)` pairs; empty by default.
    fn auxiliary_files(&self) -> Vec<(&'static str, &'static str)> {
        Vec::new()
    }
}

/// Outbound port — write content to a destination.
pub trait FileSink: Send + Sync {
    /// Write content to a specific path.
    fn write(&self, path: &std::path::Path, content: &str) -> Result<()>;

    /// Ensure the parent directory of the path exists.
    fn ensure_dir(&self, path: &std::path::Path) -> Result<()>;

    /// Human-readable sink name.
    fn name(&self) -> &'static str;
}

/// Outbound port — persist/store processed tokens.
pub trait TokenSink: Send + Sync {
    fn persist(&self, tokens: &ProcessedTokens) -> Result<()>;
    fn name(&self) -> &'static str;
}

/// Outbound port — publish/sync processed tokens to remote systems.
pub trait TokenPublish: Send + Sync {
    fn publish(&self, tokens: &ProcessedTokens) -> Result<()>;
    fn name(&self) -> &'static str;
}

/// Outbound port — emit report artifacts for processed tokens.
pub trait TokenReport: Send + Sync {
    fn report(&self, tokens: &ProcessedTokens) -> Result<String>;
    fn name(&self) -> &'static str;
}

/// A rendered component artifact: the primary code output plus any auxiliary
/// files (e.g. a companion CSS file, type declarations).
pub struct RenderedArtifact {
    /// The primary generated source (TSX, HBS template, ...).
    pub code: String,

    /// Companion CSS for this component (target-independent; shared across targets).
    pub css: Option<String>,

    /// Additional files to emit alongside the primary output, as `(filename, content)` pairs.
    pub auxiliary_files: Vec<(String, String)>,
}

impl RenderedArtifact {
    /// A code-only artifact with no companion files.
    pub fn new(code: String) -> Self {
        Self {
            code,
            css: None,
            auxiliary_files: Vec::new(),
        }
    }
}

/// A token value resolved against a design-token registry, with its type.
#[derive(Debug, Clone)]
pub struct ResolvedTokenValue {
    /// The token path that was resolved (e.g. `"colors.action.primary"`).
    pub path: String,

    /// The resolved CSS value (e.g. `"#007bff"`, `"8px"`).
    pub value: String,

    /// The token's type name (e.g. `"color"`, `"dimension"`), if known.
    pub token_type: Option<String>,
}

/// Outbound port — resolve design-token paths against a token registry.
///
/// This is the explicit cross-context boundary between the component context
/// and the (authoritative) token pipeline: components reference tokens by path,
/// and this port answers "what is the value of that token?" without the
/// component domain depending on the token domain.
pub trait TokenResolver: Send + Sync {
    /// Resolve a single token path. Returns `None` if the token does not exist.
    fn resolve(&self, path: &str) -> Option<ResolvedTokenValue>;

    /// Resolve many token paths at once (deterministic order preserved).
    fn resolve_many(&self, paths: &[String]) -> Vec<ResolvedTokenValue> {
        paths.iter().filter_map(|p| self.resolve(p)).collect()
    }

    /// Human-readable resolver name (e.g. "dtcg-registry").
    fn name(&self) -> &'static str;
}

/// Outbound port — render a compiled component into target framework code.
///
/// Backends consume the canonical [`CompiledComponent`] IR (validated spec +
/// resolved styles) and a [`TargetProfile`]; they must not re-derive semantics
/// or redefine the component's contract.
pub trait ComponentRenderer {
    /// Render `compiled` for `target`, producing the framework artifact.
    fn render_component(
        &self,
        compiled: &CompiledComponent,
        target: &TargetProfile,
    ) -> Result<RenderedArtifact>;

    /// The target name this renderer produces (e.g. "react", "handlebars").
    fn target_name(&self) -> &str;

    /// File extension for the primary generated output (e.g. "tsx", "hbs").
    fn extension(&self) -> &str;

    /// Output subdirectory pattern (e.g. "components", "templates").
    fn output_subdir(&self) -> &str {
        "components"
    }
}

/// Outbound port — materialize a token registry as on-disk DTCG 2025.10 schema files.
///
/// This is the seam that makes a Figma-sourced domain indistinguishable
/// downstream from a file-based domain: the inbound adapter normalizes an
/// external source into a `TokenRegistry`, and this port writes it back to
/// disk as DTCG schema files (a resolver document + per-viewport override
/// files, plus a base file for static tokens). The normal `file` ingest
/// path then reads those files back through `resolver::resolve_responsive`,
/// so `figma` and `file` sources share a single viewport-resolution path.
///
/// Implementations must be pure with respect to the registry: the emitted
/// files, when re-parsed, must reproduce the same token values and
/// per-viewport structure as the input registry.
pub trait DtcgWriter: Send + Sync {
    /// Materialize `registry` into DTCG schema files under `dir`, named
    /// after the domain's output filename.
    ///
    /// `name` prefixes every emitted file (the domain's `output.filename`,
    /// e.g. `typography`), mirroring a hand-authored token set such as
    /// `<name>.base.json` (static) or `<name>.<viewport>.json` (responsive)
    /// plus `<name>.resolver.json`, so materialized and hand-authored domains
    /// share one file shape.
    ///
    /// `viewports` is the ordered, de-duplicated (mobile-first) list of
    /// responsive viewports to emit as resolver modifier contexts. The
    /// first viewport's values merge into the base file (the complete
    /// mobile-first state); each additional viewport gets one override
    /// file. When the registry carries no responsive tokens (all
    /// `scope = None`), `viewports` is empty and a single base file is
    /// written instead of a resolver document.
    ///
    /// Returns the paths written (resolver document, per-viewport override
    /// files, and/or the base file), in a deterministic order, so callers
    /// can log what was emitted.
    fn write_responsive(
        &self,
        dir: &Path,
        name: &str,
        registry: &TokenRegistry,
        viewports: &[String],
    ) -> Result<Vec<std::path::PathBuf>>;

    /// Human-readable writer name.
    fn name(&self) -> &'static str;
}

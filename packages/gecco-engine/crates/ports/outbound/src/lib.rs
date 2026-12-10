//! Outbound adapter contracts.
//!
//! These traits define how the system emits data to the outside world.

pub mod dtcg;

use anyhow::Result;
use domain_tokens::{ProcessedTokens, TokenNaming, TokenRegistry};
use std::collections::HashMap;
use std::path::Path;

pub use port_artifacts::FileSink;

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

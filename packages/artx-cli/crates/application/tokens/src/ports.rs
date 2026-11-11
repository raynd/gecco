//! Driven contracts required by token use cases.

use anyhow::Result;
use artx_domain_tokens::TokenRegistry;
use artx_port_outbound::TokenRenderer;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
pub enum DocumentFormat {
    Json,
    Yaml,
}

/// Serialize a registry using the adapter's configured document shape.
pub trait TokenSerializer {
    fn serialize(&self, tokens: &TokenRegistry, format: DocumentFormat) -> Result<String>;
}

pub trait ValidationCheck: Send + Sync {
    fn check(&self) -> Result<()>;
}

impl<F: Fn() -> Result<()> + Send + Sync> ValidationCheck for F {
    fn check(&self) -> Result<()> {
        self()
    }
}

/// Validation retrieval is deliberately separate from materializing build loads.
pub trait ValidationSource: Send + Sync {
    fn preflight(&self) -> Result<()>;
    fn needs_viewport_order(&self) -> bool {
        false
    }
    fn load(&self, viewport_order: &[String]) -> Result<Option<TokenRegistry>>;
}

pub trait DirectoryProbe: Send + Sync {
    fn ensure_writable(&self, directory: &Path) -> Result<()>;
}

#[derive(Clone, Copy)]
pub enum RemovalKind {
    Directory,
    File,
}

pub trait ArtifactRemover {
    /// Return the display path after removal, or `None` when absent.
    fn remove(&self, path: &Path, kind: RemovalKind) -> Result<Option<PathBuf>>;
}

/// Retrieve tokens from an already configured source.
///
/// Unlike the payload-parsing `TokenSource`, this boundary includes transport,
/// file/resolver composition and any configured source materialization. A load
/// may write materialized source files; it is not a side-effect-free preview.
/// Credentials, source paths and format-specific options belong to adapters.
pub trait TokenLoader: Send + Sync {
    /// Load in the project's viewport order. An empty order preserves the
    /// source's legacy ordering. Scope normalization, alias resolution and
    /// expression evaluation remain subsequent application/build stages.
    fn load(&self, viewport_order: &[String]) -> Result<TokenRegistry>;

    /// Source identity for diagnostics (for example, "file" or "figma").
    fn name(&self) -> &'static str;
}

/// Configured generation pre-step, including source-file delivery.
pub trait TokenGenerator: Send + Sync {
    /// Generate before breakpoint reads and ingestion; return renderer metadata.
    fn generate(&self) -> Result<HashMap<String, String>>;
}

/// An optional external breakpoint source. `None` means absent, not invalid.
pub trait BreakpointLoader: Send + Sync {
    fn load(&self) -> Result<Option<TokenRegistry>>;
    fn label(&self) -> String;
}

/// Format-only lookup, deliberately separate from source/handler composition.
pub trait RendererRegistry {
    fn renderer(&self, format: &str) -> Option<&dyn TokenRenderer>;
}

#[derive(Debug)]
pub struct MissingGenerationTarget;

impl std::fmt::Display for MissingGenerationTarget {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Generated domain requires source.config as the output token path")
    }
}

impl std::error::Error for MissingGenerationTarget {}

//! Generic artifact I/O contracts shared by independent compiler applications.

use anyhow::Result;
use std::path::{Path, PathBuf};

/// Outbound port for writing generated files.
pub trait FileSink: Send + Sync {
    fn write(&self, path: &Path, content: &str) -> Result<()>;
    fn ensure_dir(&self, path: &Path) -> Result<()>;
    fn name(&self) -> &'static str;
}

/// Outbound port for checking that an output directory can be written to.
pub trait DirectoryProbe: Send + Sync {
    fn ensure_writable(&self, directory: &Path) -> Result<()>;
}

#[derive(Clone, Copy)]
pub enum RemovalKind {
    Directory,
    File,
}

/// Outbound port for removing generated artifacts.
pub trait ArtifactRemover {
    fn remove(&self, path: &Path, kind: RemovalKind) -> Result<Option<PathBuf>>;
}

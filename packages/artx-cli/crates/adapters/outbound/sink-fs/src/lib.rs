//! Filesystem sink adapter.
//!
//! Implements the `FileSink` port to write generated artifacts to the local disk.

use anyhow::Result;
use artx_port_outbound::FileSink;
use std::fs;
use std::path::Path;

pub struct FileSystemSink;

impl FileSink for FileSystemSink {
    fn write(&self, path: &Path, content: &str) -> Result<()> {
        // The caller should call ensure_dir first, but we can be safe.
        fs::write(path, content)
            .map_err(|e| anyhow::anyhow!("Failed to write file {}: {}", path.display(), e))
    }

    fn ensure_dir(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                anyhow::anyhow!("Failed to create directory {}: {}", parent.display(), e)
            })
        } else {
            Ok(())
        }
    }

    fn name(&self) -> &'static str {
        "filesystem"
    }
}

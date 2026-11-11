//! Filesystem sink adapter.
//!
//! Implements the `FileSink` port to write generated artifacts to the local disk.

use anyhow::{Context, Result};
use artx_application_tokens::ports::{ArtifactRemover, DirectoryProbe, RemovalKind};
use artx_port_outbound::FileSink;
use std::fs;
use std::path::{Path, PathBuf};

pub struct FileSystemSink;

impl ArtifactRemover for FileSystemSink {
    fn remove(&self, path: &Path, kind: RemovalKind) -> Result<Option<PathBuf>> {
        if !path.exists() {
            return Ok(None);
        }
        let display = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        match kind {
            RemovalKind::Directory => fs::remove_dir_all(path)
                .with_context(|| format!("Failed to remove directory: {}", display.display()))?,
            RemovalKind::File => fs::remove_file(path)
                .with_context(|| format!("Failed to remove file: {}", display.display()))?,
        }
        Ok(Some(display))
    }
}

impl DirectoryProbe for FileSystemSink {
    fn ensure_writable(&self, directory: &Path) -> Result<()> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        if !directory.exists() {
            fs::create_dir_all(directory)?;
        }
        for _ in 0..16 {
            let path = directory.join(format!(
                ".artx-write-probe-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(file) => {
                    drop(file);
                    fs::remove_file(path)?;
                    return Ok(());
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            }
        }
        anyhow::bail!(
            "Could not create a unique writability probe in {}",
            directory.display()
        )
    }
}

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

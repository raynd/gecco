//! Dependency Injection container for Artx CLI.
//!
//! This container manages the concrete implementations of ports, allowing
//! the CLI to switch adapters without changing business logic in commands.

use artx_adapter_sink_fs::FileSystemSink;
use artx_adapter_tokens_file::DtcgAdapter;
use artx_port_inbound::TokenSource;
use artx_port_outbound::FileSink;
use std::sync::Arc;

/// The Composition Root's dependency container.
pub struct Container {
    pub sink: Arc<dyn FileSink>,
    pub tokens_file_source: Arc<dyn TokenSource>,
}

impl Container {
    /// Initialize the container with concrete production adapters.
    pub fn new() -> Self {
        Self {
            sink: Arc::new(FileSystemSink),
            tokens_file_source: Arc::new(DtcgAdapter),
        }
    }

    /// Returns the source adapter for file-based tokens (DTCG).
    pub fn get_tokens_file_source(&self) -> Arc<dyn TokenSource> {
        self.tokens_file_source.clone()
    }

    /// Returns the sink for filesystem output.
    pub fn get_sink(&self) -> Arc<dyn FileSink> {
        self.sink.clone()
    }
}

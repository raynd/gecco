//! Outbound sink port.
//!
//! `TokenSink` is an outbound adapter contract for persisting processed tokens
//! to storage systems (filesystem stores, databases, object storage, etc.).
//!
//! This is a Phase 5.5 extension point and is not wired into the CLI yet.

use anyhow::Result;

use crate::domain::handler::ProcessedTokens;

/// Outbound port — persist/store processed tokens.
#[allow(dead_code)]
pub trait TokenSink: Send + Sync {
    /// Persist processed tokens to a sink-specific destination.
    fn persist(&self, tokens: &ProcessedTokens) -> Result<()>;

    /// Human-readable sink name.
    fn name(&self) -> &'static str;
}

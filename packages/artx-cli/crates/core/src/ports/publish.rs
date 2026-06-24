//! Outbound publish port.
//!
//! `TokenPublish` is an outbound adapter contract for syncing processed tokens
//! to remote systems (APIs, registries, sync services, etc.).
//!
//! This is a Phase 5.5 extension point and is not wired into the CLI yet.

use anyhow::Result;

use crate::domain::handler::ProcessedTokens;

/// Outbound port — publish/sync processed tokens to remote systems.
#[allow(dead_code)]
pub trait TokenPublish: Send + Sync {
    /// Publish processed tokens to a publisher-specific destination.
    fn publish(&self, tokens: &ProcessedTokens) -> Result<()>;

    /// Human-readable publisher name.
    fn name(&self) -> &'static str;
}

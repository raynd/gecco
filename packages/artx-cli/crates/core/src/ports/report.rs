//! Outbound reporting port.
//!
//! `TokenReport` is an outbound adapter contract for creating report artifacts
//! from processed tokens (validation reports, summaries, audit payloads, etc.).
//!
//! This is a Phase 5.5 extension point and is not wired into the CLI yet.

use anyhow::Result;

use crate::domain::handler::ProcessedTokens;

/// Outbound port — emit report artifacts for processed tokens.
#[allow(dead_code)]
pub trait TokenReport: Send + Sync {
    /// Generate a report payload from processed tokens.
    fn report(&self, tokens: &ProcessedTokens) -> Result<String>;

    /// Human-readable report adapter name.
    fn name(&self) -> &'static str;
}

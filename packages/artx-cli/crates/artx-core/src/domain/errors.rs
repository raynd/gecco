//! Domain errors — typed error conditions.
//!
//! These errors represent domain-level failures that can occur during
//! token computation. They contain no infrastructure details (no file paths,
//! no HTTP status codes).
//!
//! Adapters catch these and convert them to appropriate external errors.

/// Domain-specific error conditions.
#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    /// No tokens were provided for computation.
    #[error("Empty type list — nothing to compute")]
    EmptyTypeList,

    /// A computation step failed.
    #[error("Domain computation failed: {0}")]
    ComputeError(String),
}

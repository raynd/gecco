//! Spacing domain handler — layout tokens and responsive spacing.
//!
//! This crate provides domain-specific handling for spacing tokens,
//! including responsive scaling and validation.

pub mod handler;
pub mod models;

pub use handler::SpacingHandler;
pub use models::{SpacingMetadata, SpacingToken, SpacingTokenBatch};

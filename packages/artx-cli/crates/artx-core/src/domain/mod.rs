//! Domain layer — pure design system logic.
//!
//! This module contains all domain concepts:
//!
//! - `models`: Core data structures (no serde, no I/O)
//! - `errors`: Domain-specific error types
//! - `naming`: Token naming pattern system
//! - `typography`: Typography computation engine

pub mod errors;
pub mod models;
pub mod naming;
pub mod typography;

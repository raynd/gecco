//! Domain layer — pure design system logic.
//!
//! This module contains all domain concepts:
//!
//! - `models`: Core data structures (no serde, no I/O)
//! - `dtcg`: W3C DTCG spec canonical types
//! - `resolver`: Reference resolution, type inheritance, cycle detection
//! - `errors`: Domain-specific error types
//! - `naming`: Token naming pattern system
//! - `format`: Shared formatting utilities
//! - `typography`: Typography computation engine

pub mod dtcg;
pub mod errors;
pub mod format;
pub mod models;
pub mod naming;
pub mod resolver;
pub mod typography;

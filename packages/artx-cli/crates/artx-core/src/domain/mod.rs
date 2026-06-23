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
//! - `handler`: Domain-specific handler trait and registry
//! - `registry`: Handler initialization and management

pub mod dtcg;
pub mod errors;
pub mod format;
pub mod handler;
pub mod models;
pub mod naming;
pub mod registry;
pub mod resolver;

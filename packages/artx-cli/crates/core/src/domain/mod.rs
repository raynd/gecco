//! Domain layer — pure design system logic.
//!
//! This module contains all domain concepts:
//!
//! - `resolver`: Reference resolution, type inheritance, cycle detection
//! - `errors`: Domain-specific error types
//! - `naming`: Token naming pattern system
//! - `format`: Shared formatting utilities
//! - `handler`: Domain-specific handler trait and registry
//! - `registry`: Handler initialization and management
//! - `typography`: Typography domain handler
//! - `colors`: Colors domain handler
//! - `spacing`: Spacing domain handler

pub mod errors;
pub mod format;
pub mod handler;
pub mod naming;
pub mod overrides;
pub mod registry;
pub mod resolver;
pub mod typography;
pub mod colors;
pub mod spacing;

//! Typography domain handler — modular scales and responsive sizing.
//!
//! This crate provides domain-specific handling for typography tokens,
//! including scale computation, responsive multipliers, and validation.

pub mod handler;
pub mod models;

pub use handler::TypographyHandler;
pub use models::{TypographyToken, TypographyMetadata};

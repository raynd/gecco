//! Colors domain handler — color palettes and theming.
//!
//! This crate provides domain-specific handling for color tokens,
//! including semantic color mapping, theme support, and validation.

pub mod handler;
pub mod models;

pub use handler::ColorsHandler;
pub use models::{ColorToken, ColorTokenBatch, ColorMetadata};

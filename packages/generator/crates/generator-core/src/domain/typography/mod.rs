//! Typography domain — modular scale computation.
//!
//! This module computes typography tokens using modular scales with
//! per-token responsive multipliers.
//!
//! # Formula
//!
//! ```text
//! fontSize[viewport] = base × scale^step × responsive[viewport]
//! ```
//!
//! - **base**: Base font size (e.g., 1.5rem)
//! - **scale**: Modular scale ratio (e.g., 1.25 for major-third)
//! - **step**: Token's position in the scale
//! - **responsive**: Per-viewport multiplier for dramatic scaling

pub mod compute;

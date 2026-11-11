//! Artx CLI library surface — shared pipeline building blocks exposed for
//! integration tests and tooling that drives the build without spawning a
//! process.
//!
//! The command entry point lives in `main.rs`; the container composes configured
//! sources behind application-owned contracts. Token commands translate options
//! and present results; build, validation, conversion, standalone generation and
//! cleanup orchestration lives in `artx-application-tokens`.

pub mod commands;
pub mod config;
pub mod container;
mod handlers;

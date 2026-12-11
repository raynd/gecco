//! Gecco CLI library surface — shared pipeline building blocks exposed for
//! integration tests and tooling that drives the build without spawning a
//! process.
//!
//! The command entry point lives in `main.rs`; the container composes configured
//! sources behind application-owned contracts. Token commands translate options
//! and present results; build, validation, conversion, standalone generation and
//! cleanup orchestration lives in `application-tokens`.

pub mod adapters;
pub mod composition;
pub mod config;
pub use adapters::inbound as commands;
pub use composition as container;

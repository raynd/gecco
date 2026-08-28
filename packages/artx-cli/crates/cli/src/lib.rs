//! Artx CLI library surface — shared pipeline building blocks exposed for
//! integration tests and tooling that drives the build without spawning a
//! process.
//!
//! The command entry point lives in `main.rs`; this crate root only re-exports
//! the pieces an out-of-process test needs to exercise the two-stage Figma → DTCG
//! ingest path (`source::ingest`) and the breakpoint subsystem (`viewport`).

pub mod commands;
pub mod config;
pub mod container;
mod handlers;
mod output;

//! Artx Generator — Core domain and ports.
//!
//! This crate contains the hexagonal core of the Artx design system:
//!
//! - **Domain**: Pure computation logic with no I/O dependencies
//! - **Ports**: Trait contracts for inbound and outbound adapters
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────────┐     ┌───────────────────┐     ┌───────────────────────┐
//! │ Inbound Adapters    │────▶│  Domain (this)    │────▶│ Outbound Adapters     │
//! │ (TokenSource impls) │     │  Pure computation │     │ (TokenRenderer, etc.) │
//! └─────────────────────┘     └───────────────────┘     └───────────────────────┘
//! ```
//!
//! # Key Principles
//!
//! 1. **No I/O**: Domain code never reads files or makes network calls
//! 2. **No serde**: Serialization is an adapter concern
//! 3. **Pure functions**: Computation is deterministic and side-effect free
//! 4. **Adapter agnostic**: Domain doesn't know about YAML, CSS, or any format

pub mod domain;
pub mod model;
pub mod ports;

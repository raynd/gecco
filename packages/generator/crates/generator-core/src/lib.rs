//! Nova Generator — Core domain and ports.
//!
//! This crate contains the hexagonal core of the Nova design system:
//!
//! - **Domain**: Pure computation logic with no I/O dependencies
//! - **Ports**: Trait contracts for source and renderer adapters
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────┐     ┌───────────────────┐     ┌──────────────────┐
//! │  Source Adapter │────▶│  Domain (this)    │────▶│ Renderer Adapter │
//! │  (adapter_yaml) │     │  Pure computation │     │ (adapter_css)    │
//! └─────────────────┘     └───────────────────┘     └──────────────────┘
//!       Implements              Contains                Implements
//!       TokenSource             - models                TokenRenderer
//!                               - compute
//!                               - naming
//! ```
//!
//! # Key Principles
//!
//! 1. **No I/O**: Domain code never reads files or makes network calls
//! 2. **No serde**: Serialization is an adapter concern
//! 3. **Pure functions**: Computation is deterministic and side-effect free
//! 4. **Adapter agnostic**: Domain doesn't know about YAML, CSS, or any format

pub mod domain;
pub mod ports;

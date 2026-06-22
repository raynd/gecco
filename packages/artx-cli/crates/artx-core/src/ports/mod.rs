//! Ports — adapter contracts.
//!
//! Ports define the boundaries between the domain and external systems.
//! Each port is a trait that adapters implement.
//!
//! # Port Types
//!
//! - **Source** (inbound): Brings data into the domain
//! - **Renderer** (outbound): Takes data out of the domain
//! - **Pipeline** (orchestration): Domain-specific build sequences
//!
//! # Hexagonal Architecture
//!
//! ```text
//! ┌─────────────────┐     ┌───────────────────┐     ┌──────────────────┐
//! │  Source Adapter │────▶│      Domain       │────▶│ Renderer Adapter │
//! │  impl Source    │     │  (pure logic)     │     │  impl Renderer   │
//! └─────────────────┘     └───────────────────┘     └──────────────────┘
//! ```

pub mod pipeline;
pub mod renderer;
pub mod source;

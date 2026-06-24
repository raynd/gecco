//! Ports — adapter contracts.
//!
//! Ports define the boundaries between the domain and external systems.
//! Each port is a trait that adapters implement.
//!
//! # Port Types
//!
//! - **Renderer** (outbound): Takes data out of the domain
//! - **Source** (inbound): Brings token data into the domain
//!
//! # Hexagonal Architecture
//!
//! ```text
//! ┌─────────────────┐     ┌───────────────────┐     ┌──────────────────┐
//! │      Domain       │────▶│ Renderer Adapter │
//! │  (pure logic)     │     │  impl Renderer   │
//! └───────────────────┘     └──────────────────┘
//! ```

pub mod renderer;
pub mod source;

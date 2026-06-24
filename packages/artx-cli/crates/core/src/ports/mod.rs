//! Ports — adapter contracts.
//!
//! Ports define the boundaries between the domain and external systems.
//! Each port is a trait that adapters implement.
//!
//! # Port Types
//!
//! - **Inbound adapters**:
//!   - `TokenSource`: brings token data into the core pipeline
//! - **Outbound adapters**:
//!   - `TokenRenderer`: renders processed tokens to output formats (current)
//!   - `TokenSink`: persists/stores processed tokens (planned)
//!   - `TokenPublish`: syncs/publishes processed tokens to remote systems (planned)
//!   - `TokenReport`: emits report artifacts from processed tokens (planned)
//!
//! # Hexagonal Architecture
//!
//! ```text
//!          inbound adapters                     outbound adapters
//! ┌─────────────────────┐   ┌───────────────────┐   ┌──────────────────┐
//! │ TokenSource Adapter │──▶│      Domain       │──▶│  TokenRenderer   │
//! │ (parser/generator)  │   │   (pure logic)    │   │   Adapter(s)     │
//! └─────────────────────┘   └───────────────────┘   └──────────────────┘
//! ```

pub mod publish;
pub mod report;
pub mod renderer;
pub mod sink;
pub mod source;

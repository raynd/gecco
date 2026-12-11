//! Component application use cases.
//!
//! Application-layer orchestration for the component compiler over its own
//! driven ports and domain types. It has no token-engine, CLI, adapter or
//! filesystem dependency.
//!
//! This is the component counterpart of `application-tokens`. Its one
//! cross-contract responsibility: compiling a validated component into the
//! canonical IR by resolving the component's design-token *references*
//! (declared in the component domain) against the token *context* supplied
//! through the [`TokenResolver`] port — the explicit boundary between the two
//! bounded contexts.

mod compile_component;
mod compile_project;
#[cfg(test)]
mod tests;
pub use compile_component::{compile_component, CompilationResult};
pub use compile_project::{compile_project, CompileReport, CompileRequest};
pub mod ports;
pub use ports::{
    ComponentRenderer, ComponentRendererRegistry, ComponentSpecLoader, RenderedArtifact,
    ResolvedTokenValue, TokenCatalogSource, TokenResolver,
};

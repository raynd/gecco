# UI component generator

The driving API is `application/src/ports/inbound.rs`. `compile_project.rs`
validates specifications and sequences loading, rendering and delivery;
`compile_component.rs` lowers token bindings into framework-neutral IR.
`domain/` defines component semantics. JSON, catalog and target-specific code
lives under `adapters/outbound/`; `composition/` wires the default sources and targets without a CLI dependency. `examples/button/` contains the reference
spec and source design tokens. Compile the tokens to a catalog before passing
them to `--token-catalog`; raw DTCG and catalog JSON are different contracts.

From the repository root: `cargo test -p domain-components -p application-components`.
This experimental generator creates reusable components, not page compositions.

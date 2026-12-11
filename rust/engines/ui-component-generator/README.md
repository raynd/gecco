# UI component generator

The configured driving API is `composition_components::ComponentEngine::compile`.
In `crates/application-components/src`, `compile_project.rs`
validates specifications and sequences loading, rendering and delivery;
`compile_component.rs` lowers token bindings into framework-neutral IR.
`crates/domain-components` defines component semantics. The application calls
the spec and catalog loaders in `crates/adapters/outbound/sources/`. The React,
Handlebars and native HTML targets in `crates/adapters/outbound/outputs/` reuse
the companion CSS renderer; CSS is not a fourth target.
`crates/composition-components` wires them without a CLI dependency. `examples/button/` contains the reference
spec. The [source design tokens](../design-token-engine/examples/component-tokens/button.tokens.json)
belong to the token engine. [Compile the tokens to a catalog](../../../docs/specifications/component-tokens.md) before passing
them to `--token-catalog`; raw DTCG and catalog JSON are different contracts.

From the repository root: `cargo test -p domain-components -p application-components`.
This experimental generator creates reusable components, not page compositions.

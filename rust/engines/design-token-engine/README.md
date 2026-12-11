# Design token engine

`crates/composition-tokens` exposes build, validate, generate, convert and clean
with production adapters. `crates/application-tokens` owns these workflows;
`crates/domain-tokens` owns values, references, expressions, scales and viewports.
The CLI supplies resolved project configuration. `--format catalog` writes the versioned handoff
to the component generator without depending on it.

Under `crates/adapters/outbound/`, `sources/` contains file and Figma readers
and configured scale generation; `outputs/` contains renderers and the DTCG
writer. The separate `port-token-parser` and `port-outbound` Cargo packages
live in `crates/ports/outbound/token-parser` and `crates/ports/outbound/token-output`.
The application owns its inbound use cases and its loader/generator ports;
the driving commands live in the CLI.

The [component-token example](examples/component-tokens/button.tokens.json) authors
Button and Input values. See the [offline catalog walkthrough](../../../docs/specifications/component-tokens.md)
to build it and generate the reference Button.

From the repository root: `cargo test -p domain-tokens -p application-tokens`.

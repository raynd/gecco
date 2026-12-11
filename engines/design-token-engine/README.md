# Design token engine

`application/src/ports/inbound.rs` exposes build, validate, generate, convert
and clean. `domain/` owns token values, references, expressions and viewports.
`adapters/outbound/` implements source retrieval and output formats;
`composition/` registers default parsers, handlers and renderers. The CLI
supplies project configuration and artifact delivery. `--format catalog` writes the versioned handoff
to the component generator without depending on it.

From the repository root: `cargo test -p domain-tokens -p application-tokens`.

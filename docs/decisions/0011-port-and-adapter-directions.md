# 0011: Name adapter directories by who initiates the call

The CLI calls each engine's configured API; the application calls sources,
renderers and delivery ports. A file containing a component specification is
input, but its loader is an **outbound** adapter: `compile_project` asks
`ComponentSpecLoader` for the specification. Figma retrieval works the same way.

Keep the driving commands in `rust/apps/gecco-cli/src/adapters/inbound/`.
In each engine, put driven implementations under `crates/adapters/outbound/`:
`sources/` retrieves or prepares inputs; `outputs/` renders or materializes
artifacts. These are groups within the outbound side, not a change to the
runtime pipeline. For example, the DTCG writer is an output adapter even
when the file adapter immediately re-reads what it wrote.

Prefer `adapters/outbound/` to `outbound-adapters/`: it pairs with
`ports/outbound/` and lets a reader find implementations first, then direction.
Classifying by file contents instead would put the spec loader on the opposite
side of the boundary from the contract it implements.

Keep each application's use-case API and driven contracts in its existing
`src/ports/{inbound,outbound}.rs` modules. The token engine's two standalone
port crates live in `crates/ports/outbound/{token-parser,token-output}/`.
Shared artifact ports, catalog wire types and filesystem delivery retain their
existing owners. Do not duplicate them or create an inbound crate for symmetry.

This refines the flat crate layout in [ADR 0010](0010-engine-assembly.md).
Only directory names change: Cargo package names, Rust imports, target names
and artifact contracts stay the same. The [repository map](../architecture/repository-structure.md)
shows the layout; the token application's `architecture` test checks crate
locations as well as allowed dependency edges.

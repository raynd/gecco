# Hexagonal architecture

Follow a build: `gecco build` → CLI reads YAML, resolves paths and translates flags → `composition_tokens::TokenEngine::build` selects loaders, optional generation, handlers, renderers and a sink → `application_tokens::build::build_project` sequences generation, viewport resolution, preparation and delivery. The CLI receives events rather than inspecting intermediate registries. A library caller can instead drive the application use case with in-memory dependencies.

| Layer | Owns | Dependency rule |
|---|---|---|
| Driving adapter | Clap, filesystem config discovery, relative-path resolution, presentation | The CLI's only **workspace production dependencies** are the two composition crates. |
| Composition | Default executable assembly for one engine; sourcing/project settings are resolved inputs, not raw CLI config | May depend on its own application, adapters and shared filesystem adapter. Never the other engine. |
| Application / inbound ports | `application-{tokens,components}/src/ports/inbound.rs` exposes use cases and request/report types. The implementations own sequencing, validation and error propagation. | Domains and required port/contract crates only. No concrete adapter, transport or CLI. |
| Domain | Token graph, expressions, viewport invariants, scale math; separately, component semantics, validation and IR | No other workspace crates. Serde and schema metadata are not infrastructure. |
| Outbound ports | `TokenLoader`, `ValidationSource`, `TokenGenerator`, `ComponentSpecLoader`, `TokenCatalogSource`, renderer and artifact contracts | Defined by consumers; domain data types can flow through the contracts. |
| Driven adapters | File parsing, Figma transport, JSON spec/catalog readers, delivery formatting and persistence | Implement inward-facing contracts. Renderer delegation to shared CSS/format adapters is an explicit exception, not permission for arbitrary adapter dependencies. |

File and Figma readers are **outbound dependencies** even though data flows in. Validation's Figma path does not materialize files; a build's Figma path does. A `TokenSource` parses a payload; a `TokenLoader` retrieves a registry. These are intentionally not one interface.

The CLI's inbound build command also supplies a `BuildReporter` implementation:
the application calls that callback to present events. Likewise, the component
JSON loader is outbound because `compile_project` calls it. See [ADR 0011](../decisions/0011-port-and-adapter-directions.md)
for how these directions map to directories.

`cargo test -p application-tokens --test architecture` reads actual Cargo normal/build declarations and checks both ownership and edge direction. Dev-only dependencies are separate: CLI parity tests deliberately instantiate production adapters. This test is not a general static proof of absence of direct standard-library I/O.

# Engine boundaries and contract ownership

**Design tokens.** `TokenEngine` exposes build, validate, generate, convert and clean. It receives resolved source, generation, naming and delivery settings. Build sequencing and selection are application policy. The token domain owns alias/expression resolution, viewport ordering, modular-scale rules and handler behavior. Source adapters retrieve and normalize data; renderer adapters project processed values into target formats. Component-specific DTCG is processed here too: see the [Button and Input example](../specifications/component-tokens.md).

**UI components.** `ComponentEngine::compile` consumes a spec and, for bound output, token catalogs. `application-components` validates and lowers into `CompiledComponent` before selecting a renderer and delivering artifacts. React, Handlebars and native HTML share component CSS generation. This is a working Button experiment, not a general page compiler. An Input token does not imply a generated Input component.

| Boundary | Authoritative source | Consumer |
|---|---|---|
| `gecco/token-catalog/1` | `rust/contracts/token-catalog`: serialized fields, version check, scoped lookup. Token renderer owns projection and production. | Component catalog reader validates and merges the artifacts. The component engine does not parse DTCG or resolve token aliases. |
| `gecco/component-spec/1` | Rust model in `domain-components`; `export_component_spec_schema` generates `contracts/component-spec/v1.schema.json`. Domain tests compare the export with the model. | Strict JSON loader; authoring tools may read the exported schema. IR and renderer instructions are internal. |
| Manifest | Public `schemas/manifest.schema.json`, embedded in the token manifest renderer and delivered alongside output. | TypeScript Storybook specimens consume generated JSON, not Rust internals. |
| Project and token inputs | Existing public URLs in `schemas/` for config, typography, scales and viewports. DTCG itself is an external standard. | CLI config, project templates and editors. Not copies of the component spec. |
| Artifact I/O | `rust/contracts/artifact-ports`: `FileSink` shared by both engines; removal and probing used by token cleanup/validation. | `rust/infrastructure/filesystem-artifacts` implements the ports. Engines select it only in composition. These are internal Rust contracts, not separately versioned network protocols. |

The CLI can coordinate both engines without either importing the other. Extraction would require packaging shared contracts and switching path dependencies, not rewriting the domain. A future agent harness should consume versioned specs, catalogs and validated artifacts; a future UI composition engine needs its own validated page schema. Neither exists here. Configured paths and `clean` assume a trusted local project: they are not a sandbox for untrusted agents.

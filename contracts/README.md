# Cross-component contracts

| Interface | Canonical definition | Producer and consumer |
|---|---|---|
| `gecco/component-spec/1` | [Exported JSON Schema](component-spec/v1.schema.json), generated from the [Rust component model](../rust/engines/ui-component-generator/crates/domain-components). A test compares the export to the model. | Authors supply JSON; the component generator's strict reader validates it. |
| `gecco/token-catalog/1` | [Wire model and scoped lookup](../rust/contracts/token-catalog/src/lib.rs). The JSON artifact is language-neutral; the Serde implementation belongs under `rust/`. | The design-token engine emits a catalog; the component generator loads the artifact, never token-engine internals. |
| Token manifest | [Manifest JSON Schema](../schemas/manifest.schema.json). Its public path predates the technology split; the renderer embeds those same bytes as a sidecar. | Token renderers produce manifests; Storybook reads them. Specimen TypeScript types describe the subset each specimen needs. |

`schemas/` otherwise owns public project configuration and token-input schemas. Do not copy the manifest schema into a second `generated-artifact/` directory. `FileSink` and the related filesystem ports are Rust interfaces, not serialized specifications: see [artifact ports](../rust/contracts/artifact-ports).

A future UI/page specification would define composition, slots and bindings for known components. It would be a separate contract and consumer, not a feature of the Button generator. No such specification, agent app or composition engine is implemented here.

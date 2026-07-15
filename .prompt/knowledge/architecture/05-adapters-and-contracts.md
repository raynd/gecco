# 05 — Adapters and Contracts

## Ports (contracts)

Ports are trait-only crates, split by direction and depending only on domains.

**Inbound** (`artx-port-inbound`):
- `TokenSource` — yields a `TokenRegistry` for the token domain.
- `ComponentSpecSource` (planned) — yields a component AST for the component domain.

**Outbound** (`artx-port-outbound`):
- `TokenRenderer` — renders processed tokens to a target format (current).
- `ComponentRenderer` (planned) — emits framework code from a component AST.
- `TokenSink` / `FileSink` — persists rendered artifacts.
- `TokenPublish` / `TokenReport` — publish/report outbound ports (future).

## Inbound adapters

- `artx-adapter-tokens-file` — DTCG JSON/YAML parsing + DTCG 2025.10 resolver
  (file/mode responsive) → `TokenSource`.
- `artx-adapter-tokens-preset` — modular-scale/preset generation → `TokenSource`.
- `artx-adapter-tokens-figma` (planned) — Figma API → `TokenSource`.
- `artx-adapter-components-json` (planned) — component spec JSON → `ComponentSpecSource`.

All inbound paths converge on a pure domain value; downstream processing is
source-agnostic.

## Outbound adapters

- Token renderers: `render-css`, `render-scss`, `render-js`, `render-json`,
  `render-manifest`, `render-storybook`.
- Component code renderers (planned): `render-react` (TSX), `render-hbs`
  (Handlebars + Zag.js binder).
- Persistence: `sink-fs` (filesystem writer).

Adapters never depend on one another — only on ports.

## Stable contracts

- **Manifest schema**: versioned output contract for consumers.
- **Renderer/source traits (ports)**: the extension seam for new targets/sources.
- **CLI config schema**: runtime behavior contract for projects
  (`schemas/config.schema.json`).
- **DTCG 2025.10 resolver**: file/mode responsive input contract
  (`sets` + `modifiers` + `resolutionOrder`).

## Consumer surfaces

- Storybook example consumes generated CSS + manifest data.
- docs app references renderer and manifest behavior.
- component systems can use artifacts without embedding CLI logic.

## Storybook consumer QA controls (example layer)

- Grid overlay and text-box trim controls are consumer-side inspection tools in
  `examples/storybook`.
- They do not change renderer contracts or emitted artifacts.

## Storybook integration baseline (implemented)

- `render-manifest` is a stable contract layer; `render-storybook` is available
  via `--format storybook`.
- Story consumers are manifest-driven; token values are not hardcoded in stories.
- Describe this as current state, not future work.

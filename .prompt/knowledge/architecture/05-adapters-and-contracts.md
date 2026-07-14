# 05 — Adapters and Contracts

## Inbound adapters

- file-based token sources (DTCG JSON/YAML parsing)
- generator presets
- future external connectors (e.g. Figma/API)

All inbound paths convert to shared internal token representations.

## Outbound adapters

- renderers for each target format
- sink layer for persistence
- future publish/report adapters

## Stable contracts

- **Manifest schema**: versioned output contract for consumers
- **Renderer traits/ports**: extension seam for new targets
- **CLI config schema**: runtime behavior contract for projects

## Consumer surfaces

- Storybook example consumes generated CSS + manifest data
- docs app references renderer and manifest behavior
- component systems can use artifacts without embedding CLI logic

## Storybook consumer QA controls (example layer)

- Grid overlay and text-box trim controls are **consumer-side inspection tools** in `examples/storybook`.
- They do not change renderer contracts or emitted token artifacts.
- Purpose: validate rhythm/leading behavior while preserving manifest-first contract semantics.

## Storybook integration baseline (implemented)

- `renderer-manifest` is implemented and treated as a stable contract layer.
- `renderer-storybook` is implemented and available via `--format storybook`.
- Story consumers are manifest-driven; token values are not hardcoded in final stories.
- Documentation and prompt context must describe this as **current state**, not future work.

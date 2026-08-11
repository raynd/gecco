# Artx — Internal Documentation

Developer notes for the current Artx workspace.

## Source of truth

- `.prompt/knowledge/README.md`
- `.prompt/knowledge/architecture/README.md`
- `.prompt/knowledge/architecture/03-cli-runtime-flow.md`
- `.prompt/knowledge/architecture/04-crate-map.md`
- `.prompt/knowledge/architecture/05-adapters-and-contracts.md`
- `.prompt/knowledge/plans/implementation-tracker.md`

## Current workspace shape

- `packages/artx-cli/` — Rust CLI workspace
- `packages/artx-create/` — TypeScript scaffolder
- `packages/artx-website/` — public website
- `docs/` — Starlight documentation app
- `examples/storybook/` — manifest-driven Storybook example

## Current CLI flow

`artx-cli` is the composition root. Inbound adapters create domain values,
domains process them, and outbound adapters render + persist outputs.

Current token outputs:

- css
- scss
- js
- json
- manifest
- storybook

Current component domain crates:

- `artx-domain-components`
- `artx-adapter-components-json`
- `artx-adapter-render-react`
- `artx-adapter-render-hbs`

## Maintenance focus

- keep docs aligned with current runtime and crate names
- keep `.prompt/context.md` concise
- keep the implementation tracker in sync with delivered work
- treat `renderer-storybook` as implemented current state

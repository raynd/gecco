# 04 — Rust Crate Map

## Core crates

- `crates/core`: domain models, processing logic, ports, and contracts
- `crates/cli`: command layer and runtime orchestration
- `crates/parser`: source parsing adapters (JSON/YAML)
- `crates/generator`: generated token presets (e.g. typography scales)

## Renderer crates

- `renderer/css`
- `renderer/scss`
- `renderer/js`
- `renderer/json`
- `renderer/manifest`
- `renderer/storybook`

Each renderer is an outbound adapter behind renderer contracts.

## Responsibility split

- `core` defines the **what**
- adapters (`parser`, `renderer`, sink integrations) define the **how**
- `cli` coordinates execution and output lifecycle


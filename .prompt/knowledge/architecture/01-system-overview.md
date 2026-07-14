# 01 — System Overview

## What Artx is

Artx is a token platform centered on a Rust CLI (`artx-cli`) that converts design inputs
into production outputs for design systems and component libraries.

## Core products in the repo

- `packages/artx-cli`: Rust token engine and CLI runtime
- `packages/artx-create`: TypeScript scaffolder
- `docs/`: Astro/Starlight documentation app
- `examples/storybook`: consumer example using generated CSS + manifest data

## Primary lifecycle

1. Ingest token sources (DTCG files, generator presets; future external sources)
2. Process through core domain pipeline
3. Render target artifacts
4. Consume artifacts in apps/docs/component systems

## Main outcomes

- deterministic build artifacts
- stable manifest contract for downstream consumers
- extensible adapter model (new sources/targets without core rewrite)


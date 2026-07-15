# 01 — System Overview

## What Artx is

Artx is a Rust-first, standards-based, framework-agnostic platform centered on a
CLI (`artx-cli`). It transforms design inputs into production outputs across two
domains:

1. **Design tokens** — ingest DTCG sources/presets, resolve + evaluate, and emit
   CSS, SCSS, JS, JSON, a versioned manifest, and Storybook stories.
2. **UI components** — (in progress) ingest component specifications and emit
   working framework code (React/TSX, Handlebars + Zag.js), driven by the same
   hexagonal engine.

## Core products in the repo

- `packages/artx-cli`: Rust token/component engine and CLI runtime
- `packages/artx-typography`: published modular-scale presets (DTCG + resolver sets)
- `packages/artx-create`: TypeScript scaffolder
- `docs/`: Astro/Starlight documentation app
- `examples/storybook`: consumer example using generated CSS + manifest data

## Primary lifecycle

1. Ingest sources (DTCG token files, presets, resolver sets; component specs;
   future external sources) via **inbound adapters**.
2. Construct a pure **domain** value (token registry or component AST).
3. Process source-agnostically (resolve, evaluate, validate).
4. Render + persist target artifacts via **outbound adapters**.
5. Consume artifacts in apps/docs/component systems.

## Main outcomes

- deterministic build artifacts
- stable manifest contract for downstream consumers
- two independent, pure domains (tokens + components)
- an extensible adapter model — new sources/targets without core rewrites
- a compiler-enforced hexagonal boundary (see `02-hexagonal-principles.md`)

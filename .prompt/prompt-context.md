# Prompt Context — Artx

> **Purpose:** Fast orientation for contributors and automation prompts.
> **Status:** v0.6.17 — install/release pipeline stable, architecture refactor complete through **Phase 8.2** + post-refactor cleanup (111 tests passing)
> **Last updated:** 2026-06-24

## What Artx is

Artx is a design-token transformation engine. It parses DTCG token inputs (JSON/YAML), resolves references, evaluates value expressions, applies domain processing, and renders outputs such as CSS/SCSS/JS/JSON.

The codebase uses a hexagonal (ports/adapters) architecture centered on a typed `TokenRegistry`.

## Current Rust crate layout

All Rust crates live in `packages/artx-cli/crates/`:

```text
core/              (artx-core)     domain model, resolver, expression parser/evaluator, handlers
cli/               (artx-cli)      clap command surface and orchestration
parser/            (parser)        DTCG JSON/YAML inbound adapter
generator/         (generator)     scale/token generation inbound adapter
renderer/css/      (renderer-css)  CSS outbound renderer
renderer/scss/     (renderer-scss) SCSS outbound renderer
renderer/js/       (renderer-js)   JS outbound renderer
renderer/json/     (renderer-json) JSON outbound renderer
```

## Pipeline (current)

`parse -> resolve_aliases -> evaluate_expressions -> process -> render`

Notes:
- Expression parsing is now canonicalized in core (`core/src/model/expression_parser.rs`).
- Evaluator and validation paths use the same parser behavior (Phase 8.2).

## Core ports and handlers

- `TokenSource` (inbound): parse/produce `TokenRegistry`
- `TokenRenderer` (outbound rendering): render processed tokens
- Outbound taxonomy stubs: `TokenSink`, `TokenPublish`, `TokenReport`
- `DomainHandler`: `process(...)` + `validate(...)`
- `DomainRegistry`: domain-handler registration and lookup

## Workspace packages (TS/web)

```text
packages/artx-create      scaffolding CLI package
packages/artx-website     docs site (Astro)
packages/artx-typography  typography presets/utilities
```

## Release/install notes

- Release flow: `.github/workflows/release.yml` builds binaries, creates GitHub Release assets, and publishes npm package.
- Runtime wrapper: `bin/artx.js` executes `bin/artx-bin`; postinstall fetches platform binary.
- Supported targets include Linux x64/arm64, macOS arm64, and Windows x64.

## Dev commands

```sh
pnpm lint
pnpm test:cli
```

## Source of truth for refactor history

See `.prompt/refactoring-plan.md` for phase-by-phase details and rationale.

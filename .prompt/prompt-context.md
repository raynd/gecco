# Prompt Context — Artx

> **Purpose:** Quick reference for diving into the project.
> **Status:** v0.6.17 — full install pipeline working, major refactoring planned
> **Current version:** v0.6.17
> **Last updated:** 2026-06-24

## What is Artx?

A **Design Token Transformation Pipeline Engine** — a specialized compiler/transpiler for design tokens. Parses DTCG-compliant token files (YAML/JSON), resolves references, applies domain-specific processing, and renders to CSS, SCSS, JS, JSON (and more in the future).

Built in **Rust** with a **Hexagonal Architecture** (Ports & Adapters). Distributed as an npm package via GitHub Packages (`@raynd` scope, private).

## Current Crate Structure (pre-refactor)

All Rust crates live under `packages/artx-cli/crates/`:

```
artx-core            → Domain core: token model, ports, naming, resolver
artx-parser          → DTCG parser (JSON + YAML → ResolvedTokenBatch)
artx-generate        → Token generation (typography scales)
artx-domain-typography → DomainHandler for typography tokens
artx-domain-colors   → DomainHandler for color tokens
artx-domain-spacing  → DomainHandler for spacing tokens
artx-render-css      → TokenRenderer → CSS custom properties
artx-render-scss     → TokenRenderer → SCSS variables
artx-render-js       → TokenRenderer → ES modules
artx-render-json     → TokenRenderer → structured JSON
artx-cli             → CLI entry point (clap), orchestrates pipeline
```

**Pipeline:** Parse → Resolve aliases → Domain handler (process + validate) → Render

## Key Traits (in artx-core)

- `DomainHandler` — `process(ResolvedTokenBatch, &TokenNaming) → ProcessedTokens` + `validate()`
- `TokenRenderer` — `render(&TokenBatch, ...) → String` + `render_processed(&ProcessedTokens, ...)`
- `DomainRegistry` — handler lookup by domain name

## TypeScript Packages

```
packages/artx-create  → `pnpm dlx @raynd/artx-create` scaffolding tool
packages/artx-website → Astro documentation site
packages/artx-typography → Typography scale presets (JS packages)
```

## Release & Install Pipeline (v0.6.15+)

- Single workflow: `.github/workflows/release.yml` (build binaries → GitHub Release → npm publish)
- `bin/artx.js` JS wrapper spawns `bin/artx-bin` (postinstall downloads from GitHub API)
- Scaffold copies `.npmrc` auth, generates `pnpm-workspace.yaml` with `allowBuilds`
- Targets: linux-x64, linux-arm64, darwin-arm64 (macos-14), windows-x64

## Development

```sh
cargo test --all              # 93 tests
cargo build --release         # Build CLI binary
pnpm lint                     # Biome (102 files)
```

## Refactoring

See `.prompt/refactoring-plan.md` for the comprehensive architecture refactoring plan.

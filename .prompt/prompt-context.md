# Prompt Context — Artx

> **Purpose:** Quick reference for diving into the project.
> **Status:** v0.6.17 — full install pipeline working, hexagonal refactor through Phase 5.5 complete
> **Current version:** v0.6.17
> **Last updated:** 2026-06-24

## What is Artx?

A **Design Token Transformation Pipeline Engine** — a specialized compiler/transpiler for design tokens. Parses DTCG-compliant token files (YAML/JSON), resolves references, applies domain-specific processing, and renders to CSS, SCSS, JS, JSON (and more in the future).

Built in **Rust** with a **Hexagonal Architecture** (Ports & Adapters). Distributed as an npm package via GitHub Packages (`@raynd` scope, private).

## Current Crate Structure (after Phase 1-5.5 refactor)

All Rust crates live under `packages/artx-cli/crates/`:

```
core/              (artx-core) → Domain core: token model, ports, naming, resolver,
                                  domain handlers (typography, colors, spacing)
cli/               (artx-cli)  → CLI entry point (clap), orchestrates pipeline
parser/            (parser)    → DTCG parser (JSON + YAML → TokenRegistry)
generator/         (generator) → Token generation (typography scales)
renderer/css/      (renderer-css)  → TokenRenderer → CSS custom properties
renderer/scss/     (renderer-scss) → TokenRenderer → SCSS variables
renderer/js/       (renderer-js)   → TokenRenderer → ES modules
renderer/json/     (renderer-json) → TokenRenderer → structured JSON
```

**8 crates total. 95 tests passing.**

**Pipeline:** Parse → Resolve aliases → Domain handler (process + validate) → Render

## Key Traits (in artx-core)

- Inbound adapter: `TokenSource` — `parse(input) → TokenRegistry`
- Outbound adapter (rendering subtype): `TokenRenderer` — `render(&ProcessedTokens, ...) → String`
- Outbound adapter stubs (Phase 5.5): `TokenSink`, `TokenPublish`, `TokenReport`
- `DomainHandler` — `process(TokenRegistry, &TokenNaming) → ProcessedTokens` + `validate()`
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
cargo test --all              # 95 tests
cargo build --release         # Build CLI binary
pnpm lint                     # Biome (102 files)
```

## Refactoring

See `.prompt/refactoring-plan.md` for the comprehensive architecture refactoring plan.

# Prompt Context — Artx

> **Purpose:** AI-friendly project reference — architecture, key paths, conventions.
> **Version:** v0.7.0 | **Tests:** 113 | **Last updated:** 2026-06-25

---

## What Artx is

A **design-token transformation engine** built in Rust. It reads DTCG-compliant token files (JSON/YAML), resolves references, evaluates math expressions, applies domain-specific processing, and renders outputs (CSS, SCSS, JS, JSON).

Distributed as a private npm package (`@raynd/artx-cli`) via GitHub Packages.

---

## Architecture

Hexagonal (ports & adapters). Core has zero knowledge of file formats.

```text
 Inbound adapters          Core                    Outbound adapters
┌─────────────────┐   ┌──────────────────┐   ┌──────────────────────┐
│ parser (JSON/   │──▶│ TokenRegistry    │──▶│ renderer-css/scss/   │
│   YAML)         │   │ Resolver         │   │   js/json            │
│ generator       │   │ Expression eval  │   │ (future: Tailwind,   │
│ (future: Figma) │   │ Domain handlers  │   │  SwiftUI, sink, …)   │
└─────────────────┘   └──────────────────┘   └──────────────────────┘
```

### Pipeline

```
parse → resolve_aliases → evaluate_expressions → process → render
```

### Ports (traits in `core/src/ports/`)

| Port | Direction | Purpose |
|------|-----------|---------|
| `TokenSource` | inbound | Produce a `TokenRegistry` from external data |
| `TokenRenderer` | outbound | Render `ProcessedTokens` to a string artifact |
| `TokenSink` | outbound (stub) | Persist/store processed tokens |
| `TokenPublish` | outbound (stub) | Sync/publish to remote systems |
| `TokenReport` | outbound (stub) | Emit report artifacts |

### Domain handlers (`core/src/domain/`)

- `DomainHandler` trait: `process()` + `validate()`
- `DomainRegistry`: lookup by domain name
- Implemented domains: **typography**, **colors**, **spacing**

### Expression engine (`core/src/model/`)

- `expression_parser.rs` — canonical nom-based parser → `ValueExpression` AST
- `expression_eval.rs` — evaluates references, binary ops, `calc()`, `clamp()`
- `value_expression.rs` — AST types (`ValueExpression`, `MathOp`)

---

## Crate layout

All Rust crates under `packages/artx-cli/crates/`:

| Crate | Package name | Role |
|-------|-------------|------|
| `core/` | artx-core | Domain model, ports, resolver, expression engine, handlers |
| `cli/` | artx-cli | Clap commands, pipeline orchestration |
| `parser/` | parser | DTCG JSON/YAML inbound adapter |
| `generator/` | generator | Typography scale generation adapter |
| `renderer/css/` | renderer-css | CSS custom properties output |
| `renderer/scss/` | renderer-scss | SCSS variables output |
| `renderer/js/` | renderer-js | ES module output |
| `renderer/json/` | renderer-json | Structured JSON output |

---

## Workspace packages (TS/web)

| Package | Purpose |
|---------|---------|
| `packages/artx-create` | `pnpm dlx @raynd/artx-create` scaffolding CLI |
| `packages/artx-website` | Astro documentation site |
| `packages/artx-typography` | Typography scale presets (JS) |

---

## Release & install

- Workflow: `.github/workflows/release.yml` — triggers on `v*` tag push
- Builds cross-platform binaries (linux-x64, linux-arm64, darwin-arm64, windows-x64)
- Publishes to GitHub Releases + npm (`@raynd` scope)
- Runtime: `bin/artx.js` wrapper → `bin/artx-bin`; postinstall fetches platform binary

---

## Dev commands

```sh
pnpm lint          # Biome check (127 files)
pnpm test:cli      # cargo test --all (113 tests)
```

---

## Configuration

- Project config: `artx.config.yaml` (version 1, domains, input paths, output formats, per-format paths, naming)
- Linting: `biome.json` (root)
- CI: `.github/workflows/ci.yml` (lint + test), `.github/workflows/release.yml`

---

## Conventions

- Commit style: conventional commits (`feat:`, `fix:`, `refactor:`, `docs:`, `chore:`)
- Pre-commit: husky + lint-staged (biome format on staged files)
- Rust edition: 2021
- No `#[allow(unused)]` unless intentional stubs

---

## Completed initiatives

- **Architecture refactoring** (Phases 1–8.2) — hexagonal ports/adapters, typed model, expression engine
- **Integration-first onboarding** (Phases 1–6) — JSON templates, no-template mode, integrate mode, configurable output paths, framework detection

## Future work

See Section 7 of `.prompt/post-refactor-initiative-integration-first-onboarding.md`:
- Watch mode (`artx watch`)
- Diagnostic command (`artx doctor`)
- Config migration path
- Monorepo support
- User-level config (`.artxrc`)

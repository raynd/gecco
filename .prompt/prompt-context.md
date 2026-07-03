# Prompt Context — Artx

> **Purpose:** Minimal project context for fast LLM onboarding.
> **Version:** v0.9.0  
> **Last updated:** 2026-07-03

## 1) Project in one sentence

Artx is a Rust-based design-token engine (DTCG JSON/YAML in, CSS/SCSS/JS/JSON out) plus a TypeScript scaffolder (`artx-create`) for project setup.

## 2) Repo layout (only what matters)

- `packages/artx-cli/` — Rust workspace (engine + adapters)
  - `crates/core` — model, resolver, expression parser/evaluator, domain handlers, ports
  - `crates/cli` — command orchestration (`build`, `validate`, `clean`, `convert`)
  - `crates/parser` — JSON/YAML inbound adapter
  - `crates/generator` — scale generation adapter
  - `crates/renderer/{css,scss,js,json}` — outbound renderers
- `packages/artx-create/` — scaffolding CLI (`standalone`, `integrate`, `no-template`)
- `packages/artx-create/templates/` — scaffold templates (YAML + JSON variants)
- `.github/workflows/` — CI/release

## 3) Core architecture

Hexagonal style (ports/adapters). Core is format-agnostic.

Pipeline:

`parse -> resolve_aliases -> evaluate_expressions -> process -> render`

Important ports in `core/src/ports/`:
- `TokenSource` (inbound)
- `TokenRenderer` (outbound)
- `TokenSink` / `TokenPublish` / `TokenReport` (stubs)

## 4) Config model

Project config is `artx.config.yaml` with `version: 1`.

Key points:
- domain-oriented config (`domains.<name>`)
- custom viewport naming supported via `settings.viewport_order` (default templates use `vpxs..vpxxl`)
- per-format outputs supported via `output.paths` (e.g. css/scss/js/json)
- backward compatibility for legacy configs is maintained in loader logic

## 5) Commands you’ll use first

```sh
pnpm lint
pnpm test:cli
pnpm cli -- --help
```

## 6) High-value edit entry points

- CLI flow: `packages/artx-cli/crates/cli/src/commands/`
- Config loading: `packages/artx-cli/crates/cli/src/config.rs`
- Rendering path/output behavior: `packages/artx-cli/crates/cli/src/output.rs`
- Parser behavior: `packages/artx-cli/crates/parser/src/{json_parser.rs,yaml_parser.rs}`
- Scaffolder prompts/modes: `packages/artx-create/src/{index.ts,prompts.ts,scaffold.ts,detector.ts}`

## 7) Release model

- Root package version is in `package.json`.
- Pushing tag `v*` triggers `.github/workflows/release.yml` for binary build + publish to GitHub Packages (via `npm publish` to `npm.pkg.github.com`).

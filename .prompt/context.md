# Project Context & AI Coding Guidelines

> **Purpose:** Deep project onboarding context for coding agents.
> **Version:** v1.6.0
> **Last updated:** 2026-08-24 (CLI `build.rs` split + cross-command de-dup + §6.9
> done; Figma → DTCG normalization plan active)

## 1) Project in one sentence

Artx is a Rust-first, hexagonal design-token engine (`artx-cli`) that transforms
DTCG sources and generated presets into multi-target outputs, plus a TypeScript
scaffolder (`artx-create`) and docs surfaces for usage and architecture.

## 2) Current state

All work through the CLI refactor is shipped. The next refactor is **Figma → DTCG
normalization** (active plan: `plans/figma-dtcg-normalization.md`).

Two independent domains (tokens, components) are processed through shared port
infrastructure. All hexagonal boundaries are enforced at compile time.

- **Domains:** `artx-domain-tokens` (DTCG model, resolution, math, handlers),
  `artx-domain-components` (component AST, props, slots, validation).
- **Ports:** `artx-port-inbound` (`TokenSource`, `ComponentSpecSource`),
  `artx-port-outbound` (`TokenRenderer`, `FileSink`, `ComponentRenderer`,
  `TokenSink`/`TokenPublish`/`TokenReport` stubs).
- **Inbound adapters:** `tokens-file`, `tokens-preset`, `tokens-scale`,
  `tokens-figma`, `components-json`.
- **Outbound adapters:** `render-css`, `-scss`, `-js`, `-json`, `-manifest`,
  `-storybook`, `-react`, `-hbs`, `sink-fs`.
- **CLI:** `artx-cli` composition root with Container-based DI.

Output formats: CSS, SCSS, JavaScript, JSON, Manifest, Storybook (+ component
renderers). Storybook is manifest-driven (no hardcoded token values); the
`.storybook/ui` specimen components (`TypeSpecimen`, `ColorPalette`,
`SpacingScale`) make types/colors/spacing visible.

## 3) Repo map (high-value only)

- `packages/artx-cli/` (Rust workspace, hexagonal layout)
  - `crates/cli/` → composition root, DI container, commands
  - `crates/domain/{tokens,components}/`
  - `crates/ports/{inbound,outbound}/`
  - `crates/adapters/inbound/{tokens-file,tokens-preset,tokens-scale,tokens-figma,components-json}/`
  - `crates/adapters/outbound/{render-css,render-scss,render-js,render-json,render-manifest,render-storybook,render-react,render-hbs,sink-fs}/`
- `examples/storybook-dtcg/` — reference consumer (file/resolver source, committed `build/`)
- `examples/storybook-figma/`, `examples/storybook-figma-foundation/` — Figma-source consumers
- `examples/storybook-modular-scale/` — scale-preset consumer
- `docs/` — Astro/Starlight docs app (single source of truth)
- `packages/artx-create/` — scaffolder CLI + templates
- `.prompt/` — planning context (this file, `codebase-summary.md`, `active-task.md`, `plans/`)

## 4) Architecture model (must preserve)

Strict hexagonal architecture with two independent domains.

**Token domain pipeline:**
`parse (TokenSource) → resolve → render (TokenRenderer) → sink (FileSink)`

**Component domain pipeline:**
`parse (ComponentSpecSource) → validate → render (ComponentRenderer) → sink`

**Architecture invariants (enforced by Cargo.toml):**

- Domains have **zero external dependencies** (pure logic only).
- Ports have **no concrete implementations** (interface definitions only).
- Adapters have **port dependencies only** (no domain cross-references).
- CLI has **port + adapter dependencies** (composition root).
- No adapter → adapter dependencies (all go through ports/domains).

## 5) Build config mental model

Config file: `artx.config.yaml` (`version: 1`).

- domain-centric config (`domains.<name>`); each domain has `source`, `output`,
  optional `generate`, optional `naming`.
- `source.type`: `file` (config/resolver) or `figma`.
- `output.formats`: `css`, `scss`, `js`, `json`, `manifest`, `storybook`.
- breakpoints/viewports flow through the render context; the DTCG resolver
  (`resolver::resolve_responsive`) is the single breakpoint-resolution mechanism.

## 6) Best first files

**Token domain:**

- `crates/domain/tokens/src/lib.rs` — DTCG model
- `crates/adapters/inbound/tokens-file/src/lib.rs` + `resolver.rs` — parsing + DTCG 2025.10 responsive resolver
- `crates/adapters/inbound/tokens-figma/src/{lib,transform}.rs` — Figma adapter
- `crates/adapters/outbound/render-manifest/src/lib.rs` — manifest contract
- `crates/adapters/outbound/render-storybook/src/lib.rs` — Storybook generation

**Component domain:**

- `crates/domain/components/src/lib.rs` — component AST
- `crates/adapters/inbound/components-json/src/lib.rs` — spec parsing
- `crates/adapters/outbound/render-{react,hbs}/src/lib.rs` — rendering

**CLI composition:**

- `crates/cli/src/main.rs` — command router (`run_configured` helper)
- `crates/cli/src/lib.rs` — Container setup + DI
- `crates/cli/src/commands/build/{mod,generation,source,viewport}.rs` — build pipeline
- `crates/cli/src/config.rs` — config model + `FigmaSourceConfig`

**Planning context:**

- `.prompt/context.md` — this file
- `.prompt/codebase-summary.md` — architecture + crate map + SDLC
- `.prompt/active-task.md` — roadmap + tracker
- `.prompt/plans/figma-dtcg-normalization.md` — active refactor plan

## 7) Validation commands (fast path)

```sh
# Full workspace tests (Rust)
cd packages/artx-cli && cargo test --workspace

# Linting
pnpm lint

# Component domain example
cd packages/artx-cli && cargo test -p artx-domain-components

# Docs build (Astro)
pnpm --filter docs build

# Token generation smoke test
cd examples/storybook-dtcg && pnpm artx:build
```

## 8) Known pitfalls / gotchas

- **Cargo.toml dependency graph is the law** — compiler enforces hexagonal boundaries.
- **Domains are zero-dependency** — don't add serde/IO to domains; move parsing to adapters.
- **CLI is the only composition root** — all DI via `Container` in `crates/cli/src/container.rs`.
- **Ports are zero-implementation** — implementations live in adapter crates.
- **Manifest must exist for Storybook** — token config requires `formats: [css, manifest, storybook]`.
- **Docs stay current** — keep `.prompt/` + `docs/` in sync with code changes.
- Keep examples in sync — `examples/` use current CLI/rendering; update configs when outputs change.

## 9) Release and CI

- Main CI: `.github/workflows/ci.yml`; Release: `.github/workflows/release.yml`.
- Tagging `v*` triggers the release build/publish flow.

## 10) Guardrails

- Hexagonal architecture is law — Cargo.toml dependency order enforces it; no shortcuts.
- Don't describe storybook/manifest as future work (both are current state).
- Keep `.prompt/context.md`, `codebase-summary.md`, and `active-task.md` in sync with code.

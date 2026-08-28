# Project Context & AI Coding Guidelines

> **Purpose:** Deep project onboarding context for coding agents.
> **Version:** v1.8.0
> **Last updated:** 2026-08-28 (Figma → DTCG normalization: steps 1–3 landed —
> fixture removal, responsive Figma transform + breakpoint-order plumbing,
> **DTCG file-shape parity** — `write_responsive` takes the domain name and emits
> `<name>.vp-0-base.json` / `<name>.vp-N-<viewport>.json` /
> `<name>.resolver.json`, with named re-ingest + parity test; **all
> fixture/offline paths removed — `figma` domains fetch the real Figma API only**.
> This session: `storybook-figma-foundation` **consolidated into
> `examples/storybook-figma` (deleted)**, the naming-agnostic **viewport axis**
> config layer landed in `config.rs` (`Settings.viewports`; consumer wiring is
> next session), docs/CI synced. Everything committed + pushed to `origin/main`.
> See `active-task.md` → RESUME CHECKPOINT for the exact next-session work list.)

## 1) Project in one sentence

Artx is a Rust-first, hexagonal design-token engine (`artx-cli`) that transforms
DTCG sources and generated presets into multi-target outputs, plus a TypeScript
scaffolder (`artx-create`) and docs surfaces for usage and architecture.

## 2) Current state

All work through the CLI refactor is shipped. The active refactor is **Figma → DTCG
normalization** (`plans/figma-dtcg-normalization.md`), **in progress, steps 1–3
landed**: a new outbound `artx-adapter-render-dtcg` (`DtcgWriter` port)
materializes a normalized `TokenRegistry` to on-disk DTCG schema files shaped
like a hand-authored set (`<name>.vp-0-base.json` = static tokens + first
viewport; `<name>.vp-N-<viewport>.json`; `<name>.resolver.json`), and the `figma`
ingest path is now two-stage (fetch → materialize → re-ingest through
`resolver::resolve_responsive`). The Figma mode-fan-out
(`breakpoints_from`/`responsive_mode`) is removed, and **all fixture/offline paths
are gone: `figma` domains always fetch the real Figma API** (PAT via
`source.figma.pat_env`; no offline build exists or is planned). Remaining:
the viewport-axis consumer wiring, the `storybook-figma` config migration
(four Figma domains + axis), the live example build + committed artifacts,
and docs tail (steps 4–6).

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
  `-storybook`, `-react`, `-hbs`, `sink-fs`, and `render-dtcg` (the
  `DtcgWriter` port that materializes a `TokenRegistry` to on-disk DTCG schema
  files).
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
  - `crates/adapters/outbound/{render-css,render-scss,render-js,render-json,render-manifest,render-storybook,render-react,render-hbs,render-dtcg,sink-fs}/`
- `examples/storybook-dtcg/` — parity reference (hand-authored DTCG + resolver; generated `build/` is gitignored + reproducible via `pnpm artx:build`; its responsive CSS is the shape Figma output must match)
- `examples/storybook-figma/` — live Figma source (all foundation domains, once migrated; `FIGMA_PAT`; commits generated DTCG artifacts), `examples/storybook-dtcg/` (hand-authored file/resolver tokens), `examples/storybook-modular-scale/` (modular-scale generation) — three source pipelines over one storybook setup (`storybook-figma-foundation` was consolidated into `storybook-figma` and deleted 2026-08-28)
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
- The optional **viewport axis** (`settings.viewports` — ordered stops; position
  = order, first name = canonical label, stop 0 = base never a media query) is
  the naming-agnostic source of truth when declared; without it, legacy
  contract-derived px-sort behavior applies. Spec:
  `docs/src/content/docs/architecture/viewport-model.mdx`.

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

# Figma example build — live API only, requires a real PAT (no offline path)
cd examples/storybook-figma && FIGMA_PAT=... pnpm artx:build
```

## 8) Known pitfalls / gotchas

- **Cargo.toml dependency graph is the law** — compiler enforces hexagonal boundaries.
- **Domains are zero-dependency** — don't add serde/IO to domains; move parsing to adapters.
- **CLI is the only composition root** — all DI via `Container` in `crates/cli/src/container.rs`.
- **Ports are zero-implementation** — implementations live in adapter crates.
- **Manifest must exist for Storybook** — token config requires `formats: [css, manifest, storybook]`.
- **Docs stay current** — keep `.prompt/` + `docs/` in sync with code changes.
- Keep examples in sync — `examples/` use current CLI/rendering; update configs when outputs change.
- **2026-08-24 audit:** Figma removal is clean — no dangling refs to removed fields
  (`breakpoints_from`, `responsive_mode`); `cargo test --workspace` green.
  **Then a blocking gap (plan step 2):** no caller produced a multi-viewport
  (`scope`-tagged) `TokenRegistry` from Figma modes — fixed: the transform fans
  out one scoped token per mode, and materialization now writes the full
  mobile-first set (named `vp-0-base.json` + per-viewport overrides + resolver,
  plan step 3).
- **`figma` domains are live-only** — the fixture/offline path was removed
  2026-08-27; a missing `FIGMA_PAT` fails the build by design.
  `fetch_and_transform_all_modes`/`transform_all_modes` remain as public
  multi-_theme_ API (future one-domain-per-theme), unwired from the CLI.
- **`viewport::load_breakpoints` precedence (plan step 4 half, fixed):**
  project-wide `settings.breakpoints` → per-domain `source.breakpoints` file
  (used by `examples/storybook-dtcg`) → `generate.breakpoints`. The per-domain
  fallback was silently dropped on 2026-08-24 and restored 2026-08-27; a fresh
  build of the parity reference again emits its `@media` blocks.
- **Materialized DTCG files are named after the domain's `output.filename`** —
  `<name>.vp-0-base.json` / `<name>.vp-N-<viewport>.json` (N ≥ 1, mobile-first;
  label = canonical viewport name) / `<name>.resolver.json`. Re-ingest derives
  the same names through `artx-adapter-render-dtcg`'s pub naming functions;
  don't hardcode file names in the CLI.
- **The viewport axis is opt-in and naming-agnostic** — `settings.viewports`
  unifies arbitrary source vocabularies (Figma modes, resolver contexts,
  breakpoint variables) onto one ordered scale. Design rules (spec in
  `docs/.../viewport-model.mdx`): position = identity (never value-sort); stop 0
  is the base — never emitted as a media query, even if it resolves to `0px`;
  source-resolved threshold beats a stop's `min_width` literal; a token scope
  claimed by no stop must fail the build (silent `:root`-only output was the
  bug), while a breakpoint-contract name matching no stop is warned + dropped.
  Config layer landed in `config.rs` 2026-08-28; consumer wiring pending
  (see `active-task.md`).
- **Figma multi-mode collections are viewports unless `mode:` selects a theme** —
  the resolver model carries one modifier axis; don't reintroduce Figma-specific
  breakpoint paths.

## 9) Release and CI

- Main CI: `.github/workflows/ci.yml`; Release: `.github/workflows/release.yml`.
- Tagging `v*` triggers the release build/publish flow.

## 10) Guardrails

- Hexagonal architecture is law — Cargo.toml dependency order enforces it; no shortcuts.
- Don't describe storybook/manifest as future work (both are current state).
- Keep `.prompt/context.md`, `codebase-summary.md`, and `active-task.md` in sync with code.

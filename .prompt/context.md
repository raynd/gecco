# Project Context & AI Coding Guidelines

> Short, precise onboarding context for coding agents. For current status and
> recent history, see [`active-task.md`](./active-task.md). For role-based
> best practices, see [`skills.md`](./skills.md).

## 1) Project in one sentence

Artx is a Rust-first, hexagonal design-token engine (`artx-cli`) that transforms
DTCG sources and generated presets into multi-target outputs, plus a TypeScript
scaffolder (`artx-create`) and docs surfaces for usage and architecture.

## 2) Current state

A `source.type: figma` domain fetches the **real Figma API** (PAT via
`source.figma.pat_env`; no offline/fixture path exists), normalizes to a
`TokenRegistry`, **materializes on-disk DTCG schema files** via the
`DtcgWriter` port (`artx-adapter-render-dtcg`), then re-ingests through the
same resolver path a hand-authored `file` source uses — figma and file
domains are pipeline-level drop-in replacements with byte-identical
downstream output (parity-tested).

The **breakpoint contract** (declared `breakpoints` domain) and the optional
**viewport axis** (`settings.viewports`) drive all responsive resolution —
see §8 for the exact precedence/rules and
`docs-developer/src/content/docs/architecture/viewport-model.mdx` for the
spec.

The **tokens domain is fully wired end-to-end**; the **components domain is a
scaffold** — domain types + validation exist, but `ComponentSpecSource`/
`components-json` and `render-react`/`-hbs` are stubs (no working component
pipeline yet). Both share the port infrastructure; all hexagonal boundaries are
enforced at compile time.

- **Domains:** `artx-domain-tokens` (DTCG model, resolution, math, handlers),
  `artx-domain-components` (component AST, props, slots, validation).
- **Ports:** `artx-port-inbound` (`TokenSource`, `ComponentSpecSource`),
  `artx-port-outbound` (`TokenRenderer`, `FileSink`, `ComponentRenderer`,
  `TokenSink`/`TokenPublish`/`TokenReport` stubs).
- **Inbound adapters:** `tokens-file`, `tokens-preset`, `tokens-scale`,
  `tokens-figma` (all live); `components-json` is a stub scaffold.
- **Outbound adapters:** shared _format_ renderers `render-css`, `-scss`,
  `-js`, `-json`; per-domain renderers `render-colors`, `render-typography`,
  `render-spacing`, `render-layout-stage` (each owns its own domain's "how" and
  delegates raw syntax output to the shared format renderers — the only permitted
  adapter → adapter dependency); plus `-manifest` (thin, domain-agnostic),
  `-storybook`, `sink-fs` (`-react`/`-hbs` are stub scaffolds — no component
  rendering yet), and `render-dtcg` (the
  `DtcgWriter` port that materializes a `TokenRegistry` to on-disk DTCG schema
  files). Per-domain renderers are where domain-specific rendering business logic
  accumulates as it grows.
- **CLI:** `artx-cli` composition root with Container-based DI.

Output formats: CSS, SCSS, JavaScript, JSON, Manifest, Storybook, Layout-Stage
(grid-container CSS) (+ component renderers). Storybook is manifest-driven (no
hardcoded token values); the `@raynd/artx-storybook-addons` specimen package
(`TypeSpecimen`, `ColorPalette`, `SpacingScale`, `StageSpecimen`) makes
types/colors/spacing/layout stage visible.

## 3) Repo map (high-value only)

- `packages/artx-cli/` (Rust workspace, hexagonal layout)
  - `crates/cli/` → composition root, DI container, commands
  - `crates/domain/{tokens,components}/`
  - `crates/ports/{inbound,outbound}/`
  - `crates/adapters/inbound/{tokens-file,tokens-preset,tokens-scale,tokens-figma,components-json}/`
  - `crates/adapters/outbound/{render-colors,render-css,render-dtcg,render-hbs,render-js,render-json,render-layout-stage,render-manifest,render-react,render-scss,render-spacing,render-storybook,render-typography,sink-fs}/`
- `examples/storybook-figma/` — live Figma source (colors/typography/spacing/
  breakpoints; `FIGMA_PAT`; commits materialized DTCG artifacts; live-verified
  2026-08-31)
- `examples/storybook-dtcg/` — hand-authored file/resolver tokens; the parity
  reference (generated `build/` is gitignored + reproducible via `pnpm artx:build`).
  Also carries a responsive `stage` domain (grid container) rendered via the
  `layout-stage` + manifest formats and consumed by `StageSpecimen`.
- `examples/storybook-modular-scale/` — modular-scale generation
- `research-discovery/` — approach-phase prototypes, not consumer examples
  - `components-sandbox/` — Vite + TS sandbox for hand-built, token-driven UI
    components (Button suite: `@layer`/`@scope` CSS, vanilla state machine,
    micro-components). Offline foundations from the Figma example's committed
    DTCG snapshot; component values provisional until the Figma Button
    collections are ingested.
- `docs-consumer/` — Astro/Starlight consumer docs app (usage-facing)
- `docs-developer/` — Astro/Starlight developer docs app (architecture, ADRs,
  contributing, generated rustdoc under `/rustdoc/`)
- `packages/artx-create/` — scaffolder CLI + templates
- `packages/artx-storybook-addons/` — React 18/19-compatible, manifest-driven
  Storybook specimens and importable inspection controls (no Storybook runtime
  dependency)
- `biome.base.json` — shared Biome policy; each TypeScript app owns a thin
  `biome.json` and a local `lint` command, while root lint orchestrates them
- `.prompt/` — AI jump-in context (this file, `codebase-summary.md`,
  `skills.md`, `active-task.md`; see `.prompt/README.md`)
- `.notes/` — human-facing strategy/vision memos (longer-form; see `.notes/README.md`)

## 4) Architecture model (must preserve)

Strict hexagonal architecture with two independent domains.

**Token domain pipeline:**
`parse (TokenSource) → resolve → render (TokenRenderer) → sink (FileSink)`

**Component domain pipeline** _(scaffold — not yet functional):_
`parse (ComponentSpecSource) → validate → render (ComponentRenderer) → sink`
The domain model + validation are real; `parse_spec` and both renderers are
stubs, so there is no working component pipeline yet.

**Architecture invariants (enforced by Cargo.toml):**

- Domains have **zero external dependencies** (pure logic only).
- Ports have **no concrete implementations** (interface definitions only).
- Adapters have **port dependencies only** (no domain cross-references) — one
  deliberate exception: per-domain renderers may also depend on the shared
  _format_ renderer crates (`render-css`/`-scss`/`-js`) as formatting building
  blocks.
- CLI has **port + adapter dependencies** (composition root).
- No other adapter → adapter dependencies (all go through ports/domains; no
  adapter depends on `cli`).

## 5) Build config mental model

Config file: `artx.config.yaml` (`version: 1`).

- domain-centric config (`domains.<name>`); each domain has `source`, `output`,
  optional `generate`, optional `naming`.
- `source.type`: `file` (config/resolver) or `figma`.
- `output.formats`: `css`, `scss`, `js`, `json`, `manifest`, `storybook`,
  `layout-stage`.
- **Per-domain renderer selection:** the container registers renderers under
  both `domain|format` keys (e.g. `colors|css`) and bare format names; today
  `artx build` resolves by **bare** name, so colors/typography/spacing flow
  through the shared renderers and only `layout-stage` selects a domain renderer
  (wiring qualified selection is an open item — see `active-task.md`).
- breakpoints/viewports flow through the render context; the DTCG resolver
  (`resolver::resolve_responsive`) is the single breakpoint-resolution mechanism.
- **Breakpoint contract:** a domain named `breakpoints` is the project-wide
  contract (ingested up-front in `build/mod.rs::load_contract`; soft-fails to
  the file/generate fallbacks when its source is unreachable).
- The optional **viewport axis** (`settings.viewports`) is the naming-agnostic
  source of order + canonical names when declared; without it, legacy
  contract-derived px-sort behavior applies. Spec:
  `docs-developer/src/content/docs/architecture/viewport-model.mdx`.

## 6) Best first files

**Token domain:**

- `crates/domain/tokens/src/lib.rs` — DTCG model
- `crates/adapters/inbound/tokens-file/src/lib.rs` + `resolver.rs` — parsing + DTCG 2025.10 responsive resolver
- `crates/adapters/inbound/tokens-figma/src/lib.rs` + `transform/mod.rs` — Figma adapter; `transform/foundation/` separates colors, spacing, typography, and breakpoint mappings/conversions; aliases, numeric conversion, collection selection, and modes stay shared
- `crates/adapters/outbound/render-dtcg/src/lib.rs` — DTCG materialization (`DtcgWriter`)
- `crates/adapters/outbound/render-colors/src/lib.rs` (and `-typography`/`-spacing`/`-layout-stage`) — per-domain renderer template: one crate per domain's "how", delegating syntax output to the shared format renderers
- `crates/adapters/outbound/render-manifest/src/lib.rs` — manifest contract
- `crates/adapters/outbound/render-storybook/src/lib.rs` — Storybook generation

**Component domain:** _(scaffold)_

- `crates/domain/components/src/lib.rs` — component AST (types + validation)
- `crates/adapters/inbound/components-json/src/lib.rs` — spec parsing (**stub**)
- `crates/adapters/outbound/render-{react,hbs}/src/lib.rs` — rendering (**stubs**)

**CLI composition:**

- `crates/cli/src/main.rs` — command router (`run_configured` helper)
- `crates/cli/src/lib.rs` — Container setup + DI
- `crates/cli/src/commands/build/{mod,generation,source,viewport}.rs` — build pipeline (`mod.rs` = orchestration + `load_contract`; `viewport.rs` = contract/axis/scopes)
- `crates/cli/src/config.rs` — config model + `FigmaSourceConfig` + `ViewportScale`

**Planning context:** see `.prompt/README.md` for the full index (context,
codebase-summary, skills, active-task).

## 7) Validation commands (fast path)

```sh
# Full workspace tests (Rust)
cd packages/artx-cli && cargo test --workspace

# Linting
pnpm lint

# Standalone Storybook type checks
cd examples/storybook-dtcg && pnpm typecheck
cd examples/storybook-figma && pnpm typecheck
cd examples/storybook-modular-scale && pnpm typecheck

# Components sandbox (lint + typecheck + Vitest + Vite build)
cd research-discovery/components-sandbox && pnpm lint && pnpm typecheck && pnpm test && pnpm artx:build && pnpm build
# Shared Storybook specimen package
pnpm --filter @raynd/artx-storybook-addons build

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
- **Per-domain renderers own the "how" for their domain** — put
  domain-specific rendering logic (e.g. contrast grouping, grid structure) in
  the domain renderer (`render-colors` & co.), not in shared renderers or the
  manifest; those stay domain-agnostic. Their only permitted dependency on
  sibling adapters is the shared format renderers (`render-css`/`-scss`/`-js`).
  Today all four are thin key-value delegations.
- **Renderer selection is bare-name today** — `artx build` looks up renderers in
  the container by bare format name; the `domain|format` keys are registered but
  not yet selected (`Container::renderer`'s fallback branch is a no-op duplicate
  lookup). Wiring domain-aware selection is an open item (see `active-task.md`).
- **Manifest must exist for Storybook** — token config requires `formats: [css, manifest, storybook]`.
- **Generated manifest imports:** DTCG/Figma Storybook TypeScript resolves
  `@build/*` through its local `tsconfig` and has a declaration fallback while
  the ignored output is absent. Runtime Storybook still requires
  `pnpm artx:build` to materialize the actual manifest and CSS.
- **Biome owns TypeScript linting:** use the pinned 2.5.11 dependency and each
  package's local `lint` script. Shared rules belong in `biome.base.json`;
  root lint delegates to nested package configs because Biome does not permit
  one scan to cross configuration roots.
- **Docs stay current** — keep `.prompt/` + `docs-consumer/`/`docs-developer/` in sync with code changes (the change policy in `codebase-summary.md` §6).
- **Keep examples in sync** — `examples/` use current CLI/rendering; update configs when outputs change.
- **`figma` domains are live-only** — the fixture/offline path was removed
  2026-08-27; a missing `FIGMA_PAT` fails the build by design.
  `fetch_and_transform_all_modes`/`transform_all_modes` remain as public
  multi-_theme_ API (future one-domain-per-theme), unwired from the CLI.
- **`viewport::load_breakpoints` precedence:** in-build contract from a
  declared `breakpoints` domain registry (computed up-front in
  `build/mod.rs::load_contract`) → project-wide `settings.breakpoints` file
  (missing = warning, invalid = error) → per-domain `source.breakpoints`
  (missing = error; used by `examples/storybook-dtcg`) → `generate.breakpoints`.
  The result is then funneled through `apply_axis` when `settings.viewports`
  is declared.
- **Materialized DTCG files are named after the domain's `output.filename`.**
  Static registries write `<name>.base.json`; responsive registries write one
  `<name>.<viewport>.json` file per canonical viewport plus
  `<name>.resolver.json`. Re-ingest derives the same names through
  `artx-adapter-render-dtcg`'s public naming functions; don't hardcode file
  names in the CLI. Re-materialization removes stale, writer-owned files for
  the same domain without deleting hand-authored siblings.
- **Figma Storybook colors use `Color Primitives`**, not `Color Semantic`.
  Collection membership is filtered at ingestion; CSS and manifest contain only
  the selected collection. Two-part numeric color paths (`cyan.100`) project as
  scale + shade, just like `colors.cyan.100`, avoiding cross-scale CSS collisions.
  Scalar palette colors read `cssVar` from the manifest token (shade variables
  live on properties).
- **Configured Figma collections must exist by exact name.** Missing entries
  fail transformation before the affected domain materializes or renders;
  errors list missing and available names. No empty CSS/manifest fallback is
  generated. An empty allow-list still means all collections; an existing empty
  collection is not a missing collection. CLI validation prints the error chain.
- **Figma token types are scope-first.** Recognized Figma scopes infer the
  domain primitive type (`FONT_FAMILY`, `FONT_WEIGHT`, numeric typography and
  layout scopes); generic `resolvedType` remains the fallback for unavailable,
  unknown, or ambiguous scopes. No variable-name heuristics are used.
- **The viewport axis is opt-in and naming-agnostic** — `settings.viewports`
  unifies arbitrary source vocabularies (Figma modes, resolver contexts,
  breakpoint variables) onto one ordered scale. Design rules (spec in
  `docs-developer/.../viewport-model.mdx`): position = identity (never value-sort); stop 0
  is the base — never emitted as a media query, even if it resolves to `0px`;
  source-resolved threshold beats a stop's `min_width` literal; a token scope
  claimed by no stop must fail the build (silent `:root`-only output was the
  bug), while a breakpoint-contract name matching no stop is warned + dropped.
  Fully wired 2026-08-31 (config → materialize → re-ingest → `normalize_scopes`
  → render; integration test `axis_mirroring_legacy_contract_is_byte_identical`).
- **Figma multi-mode collections are viewports unless `mode:` selects a theme** —
  the resolver model carries one modifier axis; don't reintroduce Figma-specific
  breakpoint paths.
- **Domain build order is sorted, not config order** — `config.domains` is a
  `HashMap`; `build`/`validate`/`clean` sort names for determinism. Don't
  rely on declaration order in config.

## 9) Release and CI

- Main CI: `.github/workflows/ci.yml`; Release: `.github/workflows/release.yml`.
- CI type-checks and builds DTCG, Figma (when `FIGMA_PAT` is available), and
  modular-scale Storybook examples independently. Each standalone example keeps
  its own lockfile and installs its own dependencies for its build job.
- Tagging `v*` triggers the release build/publish flow.

## 10) Guardrails

- Hexagonal architecture is law — Cargo.toml dependency order enforces it; no shortcuts (the single adapter → adapter exception is per-domain renderers depending on shared format renderers).
- Don't describe storybook/manifest as future work (both are current state).
- Keep `.prompt/context.md`, `codebase-summary.md`, and `active-task.md` in sync with code.
- Apply the matching role/principles from `.prompt/skills.md` for the area you're touching.

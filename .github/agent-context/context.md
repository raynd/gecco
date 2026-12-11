# Project Context & AI Coding Guidelines

> Short, precise onboarding context for coding agents. For current status and
> recent history, see [`active-task.md`](active-task.md). For role-based
> best practices, see [`skills.md`](skills.md).

## 1) Project in one sentence

Gecco (Generative Component Compiler), named after the adaptable gecko, is a
Rust-first, hexagonal design-token engine (binary `gecco`; cargo package
`gecco-cli` in `rust/apps/gecco-cli`) that transforms DTCG sources and
generated presets into multi-target outputs, compiles canonical UI component
specifications into framework implementations, and ships a TypeScript
scaffolder (`gecco-create`) and docs surfaces for usage and architecture.

## 2) Current state

A `source.type: figma` domain fetches the **real Figma API** (PAT via
`source.figma.pat_env`; no offline/fixture path exists), normalizes to a
`TokenRegistry`, **materializes on-disk DTCG schema files** via the
`DtcgWriter` port (`adapter-render-dtcg`), then re-ingests through the
same resolver path a hand-authored `file` source uses — figma and file
domains are pipeline-level drop-in replacements with byte-identical
downstream output (parity-tested).

The **viewport contract** (`domains.viewports`, static `viewport.<name>` tokens)
drives all responsive resolution. Lowercase identifiers, distinct non-negative
pixel widths and one `0px` base are required; widths determine order. There are
no configured axes, aliases or fallback sources. See §8 and
`nodejs/apps/docs-developer/src/content/docs/architecture/viewport-model.mdx` for the
spec.

The **tokens domain is fully wired end-to-end**, and the **components pipeline
works for the Button PoC** — spec JSON → `adapter-components-json` → validation
→ `application-components::compile_project` (which uses `compile_component`;
token references resolve from the versioned `gecco/token-catalog/1` artifact via
application-owned ports; `Dispatch` bindings expand per enum value in both base and
state contexts) → canonical IR → `render-react` (TSX), `render-hbs`
(Handlebars), or `render-native-html` → `sink-fs`. Target adapters delegate the
companion CSS to the shared `render-component-css` adapter. The previously
tracked output defects are fixed; see [`active-task.md`](active-task.md) for
current generated-output and parser status. `gecco/component-spec/1` is an experimental Rust/Serde contract with domain
validation and a generated, versioned JSON Schema at
`contracts/component-spec/v1.schema.json` (ADR 0008).
The strict JSON adapter validates against it recursively; its explicit lenient
mode skips schema validation. This is not a general-purpose component-platform
guarantee.

The application workspace tests
enforce declared normal/build dependency rules; Cargo alone is not that policy.
`application-tokens::build::build_project` owns the project build (ADR 0004),
including generation, contract/viewport policy and sequential output delivery.
`TokenEngine::build` supplies configured adapters; the CLI presents events.
Source retrieval uses `TokenLoader` (ADR 0003), including injected-writer
materialization. `TokenGenerator` and `RendererRegistry`
cover remaining driven boundaries; no direct infrastructure I/O reaches the
application. `prepare_tokens` (ADR 0002) remains reusable and returns processed
tokens, the pre-handler registry and typed warnings. ADR 0005 extracts the
remaining token commands: validation, conversion, standalone generation and
cleanup. `composition-tokens/src/commands.rs` composes their dependencies; validation's
`ValidationSource` keeps selected-domain Figma retrieval non-materializing.
`TokenSerializer` retains legacy document shapes, and `ArtifactRemover` and
`DirectoryProbe` keep removal/probes in the filesystem adapter.
The [runtime baseline](../../nodejs/apps/docs-developer/src/content/docs/architecture/overview.mdx)
maps those calls, known failure/side-effect gaps and the offline regression
suites to keep stable during application-layer extraction.

- **Domains:** `domain-tokens` (DTCG model, resolution, math, handlers),
  `domain-components` (component AST, props, slots, validation).
- **Application:** `application-tokens` (project build + preparation;
  owns use-case driven contracts; no CLI/adapter dependencies),
  `application-components` (owns compile orchestration and component-specific
  loader, catalog, resolver and renderer ports; depends on `domain-components`,
  shared `port-artifacts` and neutral `token-catalog`, not `domain-tokens` or
  `application-tokens`).
- **Ports:** `port-token-parser` (`TokenSource` payload parser),
  `port-outbound` (token rendering and DTCG contracts),
  `port-artifacts` (shared file sink, cleanup and probe contracts).
- **Driven source adapters:** `tokens-file`, `tokens-scale`,
  `tokens-figma` (all live); the component spec parser lives under
  `rust/engines/ui-component-generator/crates/adapters/outbound/sources/components-json` (component application's driven
  loader for `gecco/component-spec/1`); the neutral token catalog contract is
  produced by the token compiler and consumed by the component compiler.
- **Renderers:** shared _format_ renderers `render-css`, `-scss`, `-js`,
  `-json` (token-engine `crates/adapters/outbound/outputs/render-*`), plus `-manifest` (domain-agnostic)
  and `-storybook`; per-token-domain renderers `render-colors`,
  `render-typography`, `render-spacing`, `render-layout-stage` (each owns its
  domain's "how" and delegates syntax to the shared format renderers); component
  targets `render-react`, `render-hbs` and `render-native-html` implement
  `ComponentRenderer` and delegate companion CSS to `render-component-css`.
  The token engine's `render-dtcg` implements `DtcgWriter`.
  Renderer reuse is the only permitted production adapter-to-adapter dependency.
  `render-token-catalog` emits the versioned token handoff; `token-catalog-source`
  loads/merges it without importing token-engine types; `sink-fs` persists artifacts.
- **CLI:** `rust/apps/gecco-cli` (cargo package `gecco-cli`, binary `gecco`) —
  driving adapter for the configured engines.

Output formats: CSS, SCSS, JavaScript, JSON, Manifest, Storybook, Layout-Stage
(grid-container CSS), and the versioned token `catalog` handoff (+ component renderers). Storybook is manifest-driven (no
hardcoded token values); the `@raynd/gecco-storybook-addons` specimen package
(`TypeSpecimen`, `ColorPalette`, `SpacingScale`, `StageSpecimen`,
`ViewportSpecimen`) makes types/colors/spacing/layout stage and the viewport
contract visible. All three examples expose `Foundation/Viewports/Contract`;
active ranges and iframe dimensions reuse the shared viewport provider.

## 3) Repo map (high-value only)

```text
rust/apps/gecco-cli/src/adapters/inbound/     # CLI commands and presentation
rust/engines/design-token-engine/crates/       # domain, use cases, ports, adapters, composition-tokens
rust/engines/ui-component-generator/crates/    # domain, use cases, adapters, composition-components
rust/contracts/                           # catalog wire types and artifact ports
contracts/                                # language-neutral component specification
rust/infrastructure/filesystem-artifacts/      # shared filesystem implementation
nodejs/packages/                      # npm launcher, scaffolder, Storybook addon, 8 scales
nodejs/apps/                          # private docs sites and standalone Button sandbox
docs/                                     # architecture, decisions and specifications
examples/                                 # independent DTCG, Figma and modular-scale Storybooks
schemas/                                  # public project and manifest schemas
scripts/                                  # development and release tools
```

- `examples/storybook-figma/` — live Figma source (colors/typography/spacing/
  viewports; `FIGMA_PAT`; commits materialized DTCG artifacts; live-verified
  2026-08-31)
- `examples/storybook-dtcg/` — hand-authored file/resolver tokens; the parity
  reference (generated `build/` is gitignored + reproducible via `pnpm gecco:build`).
  Also carries a responsive `stage` domain (grid container) rendered via the
  `layout-stage` + manifest formats and consumed by `StageSpecimen`.
- `examples/storybook-modular-scale/` — modular-scale generation
- `nodejs/apps/components-sandbox/` — standalone Vite + TS prototype for hand-built, token-driven UI
    components (Button suite: `@layer`/`@scope` CSS, vanilla state machine,
    micro-components). Offline foundations from the Figma example's committed
    DTCG snapshot; component values provisional until the Figma Button
    collections are ingested.
- `nodejs/apps/docs-consumer/` — Astro/Starlight consumer docs app (usage-facing)
- `nodejs/apps/docs-developer/` — Astro/Starlight developer docs app (architecture, ADRs,
  contributing, generated rustdoc under `/rustdoc/`)
- `nodejs/packages/gecco-create/` — scaffolder CLI + templates
- `nodejs/packages/gecco-storybook-addons/` — React 18/19-compatible, manifest-driven
  Storybook specimens and importable inspection controls (no Storybook runtime
  dependency)
- `nodejs/biome.base.json` — shared Biome policy; each TypeScript app owns a thin
  `biome.json` and a local `lint` command, while root lint orchestrates them
- `.github/agent-context/` — AI jump-in context (this file, `codebase-summary.md`,
  `skills.md`, `active-task.md`; see `.github/agent-context/README.md`)
- `.notes/` — human-facing strategy/vision memos (longer-form; see `.notes/README.md`)

## 4) Architecture model (must preserve)

Hexagonal architecture is the target, with two independent domains; see the
current limitations below.

**Token domain pipeline:**
`application build_project: generation → viewport contract → ingest → prepare → render → deliver`

Build retrieval uses configured `TokenLoader` implementations. `TokenSource`
remains the lower-level payload parser; the materializing loader composes
an upstream loader and `DtcgWriter`, without importing concrete adapters.

**Component domain pipeline** _(experimental Button compiler):_
`parse (ComponentSpecLoader) → validate → read token-catalog/1
(TokenCatalogSource) → compile → render (ComponentRenderer) → FileSink`.
The compiled IR is target-independent; the per-target renderers emit markup and
event wiring, and the shared `render-component-css` adapter emits the identical
companion CSS for every target (conformance: same IR → same CSS bytes).

**Architecture guardrails and current boundaries:**

- Domains should remain independent of infrastructure; they use
  general-purpose dependencies including `serde` and `anyhow`.
  `domain-components` has a narrow `schemars` allow-list exception for
  deriving the published JSON Schema from its canonical model.
- Application use cases depend on their own domains and explicit driven
  contracts, not other applications, the CLI or concrete adapters. Exact
  workspace dependency allow-lists are enforced in `tests/architecture.rs`.
- Ports have **no concrete implementations** (interface definitions only).
- Adapters use crate-specific allow-lists; only adapters implementing an
  application-owned contract depend on that application. The only adapter-to-
  adapter edges are deliberate shared-renderer dependencies.
- CLI depends only on the two composition crates in production.
  Build translates config to a plan and presents application events; component
  is a thin application invocation. `TokenSource` is a driven parser
  despite its historical inbound name.
- No other adapter → adapter dependencies (all go through ports/domains; no
  adapter depends on `cli`).

## 5) Build config mental model

Config file: `gecco.config.yaml` (`version: 1`).

- domain-centric config (`domains.<name>`); each domain has `source`, `output`,
  optional `generate`, optional `naming`.
- `source.type`: `file` (config/resolver) or `figma`.
- `output.formats`: `css`, `scss`, `js`, `json`, `manifest`, `storybook`,
  `layout-stage`.
- **Per-domain renderer selection:** `composition-tokens` registers renderers under
  both `domain|format` keys (e.g. `colors|css`) and bare format names; today
  `gecco build` resolves by **bare** name, so colors/typography/spacing flow
  through the shared renderers and only `layout-stage` selects a domain renderer
  (wiring qualified selection is an open item — see `active-task.md`).
- Viewports flow through the render context; the DTCG resolver
  (`resolver::resolve_responsive`) is the single responsive-resolution mechanism.
- **Viewport contract:** `domains.viewports` is the project-wide source of names
  and widths; unavailable or invalid declared contracts fail explicitly.
- The **viewport contract** is loaded first through `TokenLoader`. Its domain
  value object validates names, widths and responsive scopes; no adapter-to-adapter
  dependency or generic dependency framework is needed. Spec:
  `nodejs/apps/docs-developer/src/content/docs/architecture/viewport-model.mdx`.

## 6) Best first files

**Token domain:**

- `rust/engines/design-token-engine/crates/domain-tokens/src/lib.rs` — DTCG model
- `rust/engines/design-token-engine/crates/application-tokens/src/` (`build.rs`, `lib.rs`, `ports/`, `report.rs`, `output.rs`) — build,
  preparation, driven contracts/events and pure policy/models
- `rust/engines/design-token-engine/crates/application-tokens/tests/{build,architecture}.rs` — in-memory use-case
  regressions and Cargo dependency checks
- `rust/engines/design-token-engine/crates/adapters/outbound/sources/tokens-{file,figma}/src/source.rs` — configured loaders
- `rust/engines/design-token-engine/crates/adapters/outbound/sources/tokens-file/src/lib.rs` + `resolver.rs` — parsing + DTCG 2025.10 responsive resolver
- `rust/engines/design-token-engine/crates/adapters/outbound/sources/tokens-figma/src/lib.rs` + `transform/mod.rs` — Figma adapter; `transform/foundation/` separates colors, spacing, typography, and breakpoint mappings/conversions; aliases, numeric conversion, collection selection, and modes stay shared
- `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-dtcg/src/lib.rs` — DTCG materialization (`DtcgWriter`)
- `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-colors/src/lib.rs` (and `-typography`/`-spacing`/`-layout-stage`) — per-domain renderer template: one crate per domain's "how", delegating syntax output to the shared format renderers
- `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-manifest/src/lib.rs` — manifest contract
- `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-storybook/src/lib.rs` — Storybook generation

**Component domain:** _(experimental Button compiler; prior output defects fixed, current gaps tracked in `active-task.md`)_

- `rust/engines/ui-component-generator/crates/domain-components/src/lib.rs` — component AST (types + validation)
- `rust/engines/ui-component-generator/crates/adapters/outbound/sources/components-json/src/lib.rs` — spec JSON parsing
- `rust/engines/ui-component-generator/crates/adapters/outbound/outputs/render-{react,hbs,native-html}/src/lib.rs` — component rendering (delegates CSS to `render-component-css`)

**CLI and engine entry points:**

- `rust/apps/gecco-cli/src/main.rs` — command router (`run_configured` helper)
- `rust/apps/gecco-cli/src/lib.rs` — CLI library modules
- `rust/engines/design-token-engine/crates/composition-tokens/src/build.rs` — configured application plan composition
- `rust/apps/gecco-cli/src/adapters/inbound/build.rs` — driving adapter and event presentation
- `rust/apps/gecco-cli/src/config.rs` — translates YAML/paths to resolved inputs in
  `composition-tokens/src/config.rs`, including Figma and generation settings
- `rust/engines/design-token-engine/crates/adapters/outbound/sources/tokens-scale/src/preset.rs` — configured generation/source delivery
- `rust/engines/design-token-engine/crates/domain-tokens/src/viewports.rs` — viewport contract invariants and responsive scope validation

**Planning context:** see `.github/agent-context/README.md` for the full index (context,
codebase-summary, skills, active-task).

## 7) Validation commands (fast path)

```sh
# Full workspace tests (Rust)
cargo test --manifest-path rust/Cargo.toml --locked --workspace

# Linting
pnpm --dir nodejs lint

# Standalone Storybook type checks
cd examples/storybook-dtcg && pnpm typecheck
cd examples/storybook-figma && pnpm typecheck
cd examples/storybook-modular-scale && pnpm typecheck

# Components sandbox (lint + typecheck + Vitest + Vite build)
cd nodejs/apps/components-sandbox && pnpm lint && pnpm typecheck && pnpm test && pnpm gecco:build && pnpm build
# Shared Storybook specimen package
pnpm --dir nodejs --filter @raynd/gecco-storybook-addons build

# Component domain example
cargo test --manifest-path rust/Cargo.toml --locked -p domain-components

# Docs build (Astro)
pnpm --dir nodejs --filter @raynd/gecco-docs-consumer build
pnpm --dir nodejs --filter @raynd/gecco-docs-developer build

# Token generation smoke test
cd examples/storybook-dtcg && pnpm gecco:build

# Figma example build — live API only, requires a real PAT (no offline path)
cd examples/storybook-figma && FIGMA_PAT=... pnpm gecco:build
```

## 8) Known pitfalls / gotchas

- **Review the Cargo.toml dependency graph** — Cargo enforces declared
  dependencies, not architectural intent.
- **Keep domains infrastructure-independent** — existing general-purpose
  dependencies include `serde` and `anyhow`; avoid adding filesystem, network
  or adapter coupling.
- `composition-{tokens,components}` own executable engine assembly and filesystem delivery. The CLI supplies resolved project settings.
- **Ports are zero-implementation** — implementations live in adapter crates.
- **Per-domain renderers own the "how" for their domain** — put
  domain-specific rendering logic (e.g. contrast grouping, grid structure) in
  the domain renderer (`render-colors` & co.), not in shared renderers or the
  manifest; those stay domain-agnostic. Their only permitted dependency on
  sibling adapters is the shared format renderers (`render-css`/`-scss`/`-js`).
  Today all four are thin key-value delegations.
- **Renderer selection is bare-name today** — `gecco build` looks up renderers in
  the engine registry by bare format name; the `domain|format` keys are registered but
  not selected. Wiring domain-aware selection is an open item (see `active-task.md`).
- **Manifest must exist for Storybook** — token config requires `formats: [css, manifest, storybook]`.
- **Generated manifest imports:** DTCG/Figma Storybook TypeScript resolves
  `@build/*` through its local `tsconfig` and has a declaration fallback while
  the ignored output is absent. Runtime Storybook still requires
  `pnpm gecco:build` to materialize the actual manifest and CSS.
- **Biome owns TypeScript linting:** use the pinned 2.5.11 dependency and each
  package's local `lint` script. Shared rules belong in `nodejs/biome.base.json`;
  root lint delegates to nested package configs because Biome does not permit
  one scan to cross configuration roots.
- **Docs stay current** — keep `.github/agent-context/` + `nodejs/apps/docs-consumer/`/`nodejs/apps/docs-developer/` in sync with code changes (the change policy in `codebase-summary.md` §6).
- **Keep examples in sync** — `examples/` use current CLI/rendering; update configs when outputs change.
- **`figma` domains are live-only** — the fixture/offline path was removed
  2026-08-27; a missing `FIGMA_PAT` fails the build by design.
  `fetch_and_transform_all_modes`/`transform_all_modes` remain as public
  multi-_theme_ API (future one-domain-per-theme), unwired from the CLI.
- **Viewport contract:** application `build::load_contract` loads
  `domains.viewports` before selected domain builds and reuses the successful
  registry. Invalid or unavailable declared contracts fail. Static-only projects
  may omit the contract; responsive sources may not. Validation uses its own
  non-materializing `ValidationSource` for the contract.
- **Materialized DTCG files are named after the domain's `output.filename`.**
  Static registries write `<name>.base.json`; responsive registries write one
  `<name>.<viewport>.json` file per canonical viewport plus
  `<name>.resolver.json`. Re-ingest derives the same names through
  `adapter-render-dtcg`'s public naming functions; don't hardcode file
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
- **Viewport conventions (ADR 0006):** `viewport.<name>` uses lowercase
  identifiers. Thresholds must resolve to distinct finite non-negative px
  dimensions with one `0px` base. Sort by width; the base has no media query.
  Resolver contexts and normalized Figma mode names must match the contract.
  Unknown names fail, with no translation. Removed YAML axis/mode-map/fallback
  fields are rejected. The live Figma example needs its former collection and
  variable group renamed to `Viewports` and `viewport/*` before fetching.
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

- Review dependency direction explicitly; Cargo alone does not enforce
  hexagonal boundaries. Existing adapter reuse is described in §4.
- Don't describe storybook/manifest as future work (both are current state).
- Keep `.github/agent-context/context.md`, `codebase-summary.md`, and `active-task.md` in sync with code.
- Apply the matching role/principles from `.github/agent-context/skills.md` for the area you're touching.

# Prompt Context — Artx

> **Purpose:** Deep project onboarding context for coding agents.
> **Version:** v1.2.0  
> **Last updated:** 2026-08-11 (Phase 6/7 complete, component domain implemented)

## 1) Project in one sentence

Artx is a Rust-first, hexagonal design-token engine (`artx-cli`) that transforms
DTCG sources and generated presets into multi-target outputs, plus a TypeScript
scaffolder (`artx-create`) and docs surfaces for usage and architecture.

## 2) Current state (important)

**Phases 0-7 Complete. Phase 8 Starting: Figma → DTCG Integration.**

`artx-cli` is the composition root for the hexagonal design-token pipeline.
Two independent domains (tokens, components) are processed through shared port
infrastructure. All hexagonal boundaries are enforced at compile time.

Current architecture state:
- **Two independent domains:**
  - `artx-domain-tokens` — DTCG token model, resolution, math, handlers
  - `artx-domain-components` — UI component AST, props, slots, validation
- **Pure ports (contracts):**
  - `artx-port-inbound` — `TokenSource` trait + ComponentSpecSource (planned)
  - `artx-port-outbound` — `TokenRenderer` + FileSink traits
- **Inbound adapters** (source implementations):
  - `artx-adapter-tokens-file` — JSON/YAML parsing
  - `artx-adapter-tokens-preset` — scale/preset generation
  - `artx-adapter-tokens-scale` — scale computation alternative
  - `artx-adapter-tokens-figma` — Figma API integration (scaffolded, Phase 8)
  - `artx-adapter-components-json` — component spec parsing
- **Outbound adapters** (render/sink implementations):
  - `artx-adapter-render-css`, `-scss`, `-js`, `-json` — format renderers
  - `artx-adapter-render-manifest` — versioned token manifest
  - `artx-adapter-render-storybook` — manifest-driven Storybook stories
  - `artx-adapter-render-react` — component → TSX (Phase 6)
  - `artx-adapter-render-hbs` — component → Handlebars (Phase 6)
  - `artx-adapter-sink-fs` — filesystem writer
- **CLI composition root:** `artx-cli` with Container-based dependency injection

Implemented output formats in token pipeline:
- CSS custom properties
- SCSS variables
- JavaScript ES modules
- JSON (nested)
- Manifest (versioned contract with metadata)
- Storybook (manifest-driven stories with specimens)

Component domain (Phase 6):
- JSON component spec parsing
- React TSX generation with TypeScript types
- Handlebars template generation with Zag.js bindings
- CLI command: `artx component`

Current Storybook UX baseline:
- default Storybook light shell (no custom manager chrome theme)
- typography specimen supports value/spec toggle
- vertical rhythm grid overlay supports selectable px spacing
- typography text-box trim toggle is available for leading inspection
- manifest-driven story generation (no hardcoded token values)

## 3) Repo map (high-value only)

- `packages/artx-cli/` (Rust workspace, hexagonal layout)
  - `crates/cli/` → `artx-cli` (composition root, DI container, commands)
  - `crates/domain/tokens/` → `artx-domain-tokens` (DTCG model, resolution, math)
  - `crates/domain/components/` → `artx-domain-components` (component AST, validation)
  - `crates/ports/inbound/` → `artx-port-inbound` (TokenSource trait)
  - `crates/ports/outbound/` → `artx-port-outbound` (TokenRenderer, FileSink traits)
  - `crates/adapters/inbound/`
    - `tokens-file/` → `artx-adapter-tokens-file` (JSON/YAML parser)
    - `tokens-preset/` → `artx-adapter-tokens-preset` (scale/preset generation)
    - `tokens-scale/` → `artx-adapter-tokens-scale` (scale computation)
    - `tokens-figma/` → `artx-adapter-tokens-figma` (Figma API, Phase 8)
    - `components-json/` → `artx-adapter-components-json` (component spec parser)
  - `crates/adapters/outbound/`
    - `render-css/` → `artx-adapter-render-css` (CSS custom properties)
    - `render-scss/` → `artx-adapter-render-scss` (SCSS variables)
    - `render-js/` → `artx-adapter-render-js` (JavaScript modules)
    - `render-json/` → `artx-adapter-render-json` (JSON output)
    - `render-manifest/` → `artx-adapter-render-manifest` (versioned manifest)
    - `render-storybook/` → `artx-adapter-render-storybook` (Storybook stories)
    - `render-react/` → `artx-adapter-render-react` (React TSX, Phase 6)
    - `render-hbs/` → `artx-adapter-render-hbs` (Handlebars, Phase 6)
    - `sink-fs/` → `artx-adapter-sink-fs` (filesystem writer)
- `examples/storybook/` — reference consumer app for generated CSS + manifest + Storybook
- `docs/` — Astro/Starlight docs app
- `packages/artx-create/` — scaffolder CLI + templates
- `.prompt/` — active planning context (architecture, plans, onboarding)

## 4) Architecture model (must preserve)

Strict hexagonal architecture with two independent domains:

**Token domain pipeline:**
`parse (TokenSource) → resolve → render (TokenRenderer) → sink (FileSink)`

**Component domain pipeline:**
`parse (ComponentSpecSource) → validate → render (ComponentRenderer) → sink (FileSink)`

**Shared port layer:**
- `artx-port-inbound` — source traits (token, component)
- `artx-port-outbound` — render + sink traits (token, component)

**Architecture invariants (enforced by Cargo.toml):**
- Domains have **zero external dependencies** (pure logic only)
- Ports have **no concrete implementations** (interface definitions only)
- Adapters have **port dependencies only** (no domain cross-references)
- CLI has **port + adapter dependencies** (composition root)
- No adapter → adapter dependencies (all go through ports/domains)

Current ports in use:
- `TokenSource` (inbound) — `TokenRenderer`, `FileSink` (outbound)
- `ComponentSpecSource` (inbound, planned) — `ComponentRenderer`, `FileSink` (outbound)
- Future: `TokenPublish`, `TokenReport` (outbound stubs)

## 5) Build config mental model

Config file: `artx.config.yaml` (`version: 1`)

Key invariants:
- domain-centric config (`domains.<name>`)
- each domain has `source`, `output`, optional `generate`, optional `naming`
- `output.formats` now supports `manifest` and `storybook`
- `output.paths` can override file locations per format
- breakpoints/viewports flow through render context

## 6) Storybook epic contracts (now baseline)

### Manifest contract
- generated at `build/{domain}/manifest/{domain}.manifest.json`
- includes groups/tokens/properties/values
- values keyed by viewport name (or `static`)
- includes px conversion and WCAG data where relevant

### Storybook renderer contract
- generated at `build/{domain}/storybook/{domain}.stories.tsx`
- generated stories import `../manifest/{domain}.manifest.json`
- domain-aware Storybook title mapping:
  - typography -> `Foundation/Typography`
  - colors -> `Foundation/Colors`
  - spacing -> `Foundation/Spacing`

### Consumer pattern
- visual runtime styles come from generated CSS files
- structured docs tables/cards come from manifest JSON
- no hardcoded token values in final story implementations

## 7) Best first files when diving in

**Token domain (current + Phase 8):**
- `packages/artx-cli/crates/domain/tokens/src/lib.rs` — DTCG model
- `packages/artx-cli/crates/adapters/inbound/tokens-file/src/lib.rs` — parsing
- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/lib.rs` — **Phase 8 entry point**
- `packages/artx-cli/crates/adapters/outbound/render-manifest/src/lib.rs` — manifest contract
- `packages/artx-cli/crates/adapters/outbound/render-storybook/src/lib.rs` — Storybook generation

**Component domain (Phase 6, reference):**
- `packages/artx-cli/crates/domain/components/src/lib.rs` — component AST
- `packages/artx-cli/crates/adapters/inbound/components-json/src/lib.rs` — spec parsing
- `packages/artx-cli/crates/adapters/outbound/render-react/src/lib.rs` — React rendering
- `packages/artx-cli/crates/adapters/outbound/render-hbs/src/lib.rs` — Handlebars rendering

**CLI composition (entry point):**
- `packages/artx-cli/crates/cli/src/main.rs` — command router
- `packages/artx-cli/crates/cli/src/lib.rs` — Container setup + DI
- `packages/artx-cli/crates/cli/src/commands/build.rs` — token build command
- `packages/artx-cli/crates/cli/src/commands/component.rs` — component command

**Docs (source of truth after code):**
- `.prompt/knowledge/architecture/04-crate-map.md` — current workspace structure
- `docs/src/content/docs/architecture/crates.mdx` — public docs
- `docs/src/content/docs/adapters/parser.mdx`, `scale-generator.mdx`
- `docs/src/content/docs/architecture/hexagonal.mdx`

**Planning context:**
- `.prompt/knowledge/plans/implementation-tracker.md` — Phase 8 + remaining work
- `.prompt/knowledge/plans/roadmap.md` — timeline + priorities
- `.prompt/knowledge/plans/work-queue.md` — current sprint items
- `.prompt/onboarding.md` — quick start

## 8) Validation commands (fast path)

```sh
# Full workspace tests (Rust)
cd packages/artx-cli
cargo test --workspace

# Linting check
cd /repo/root
pnpm lint

# Component domain example
cd packages/artx-cli
cargo test -p artx-domain-components

# Docs build (Astro)
pnpm --filter docs build

# Token generation smoke test
cd examples/storybook
pnpm artx:build

# Phase 8 entry point (Figma adapter, scaffolded)
cd packages/artx-cli/crates/adapters/inbound/tokens-figma
cargo build
```

## 9) Known pitfalls / gotchas

- **Cargo.toml dependency graph is the law** — compiler enforces hexagonal boundaries. If a build fails on dependency order, check the invariants above before trying workarounds.
- **Domains are zero-dependency** — don't add serde/IO to domains; move parsing to adapters.
- **CLI is the only composition root** — all DI happens via Container in `artx-cli/src/lib.rs`. Avoid singletons or global state.
- **Ports are zero-implementation** — port crates are trait definitions only. Implementations live in adapter crates.
- **Manifest must exist for Storybook** — token config requires: `formats: [css, manifest, storybook]` (manifest alone doesn't render).
- **Docs stay current or agents get lost** — architecture docs in `.prompt/knowledge/` are the source of truth. Keep them in sync with code.
- **Phase 8 entry point** — `artx-adapter-tokens-figma` is scaffolded. Figma API client + DTCG transformer go here.
- If CI node cache fails, check if `.gitignore` is intentionally excluding lock files (avoid cache-dependency assumptions).
- Keep examples in sync — `/examples/storybook/` uses current CLI/rendering; if outputs change, update the example config too.

## 10) Release and CI

- Main CI: `.github/workflows/ci.yml`
- Release workflow: `.github/workflows/release.yml`
- Tagging `v*` triggers release build/publish flow.

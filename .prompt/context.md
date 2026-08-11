# Prompt Context — Artx

> **Purpose:** Deep project onboarding context for coding agents.
> **Version:** v1.1.0  
> **Last updated:** 2026-07-10

## 1) Project in one sentence

Artx is a Rust-first, hexagonal design-token engine (`artx-cli`) that transforms
DTCG sources and generated presets into multi-target outputs, plus a TypeScript
scaffolder (`artx-create`) and docs surfaces for usage and architecture.

## 2) Current state (important)

`artx-cli` is the composition root for the hexagonal design-token pipeline.
The core runtime is stable: inbound adapters feed pure domains, outbound
adapters render outputs, and the CLI wires ports to concrete implementations.

Current architecture state:
- `artx-cli` crate uses Container for DI
- Ports define contracts (`TokenSource`, `FileSink`, `TokenRenderer`)
- Adapters implement ports (no cross-adapter dependencies)
- Domains contain pure business logic (no IO)

Implemented output formats in CLI build pipeline:
- `css`
- `scss`
- `js`
- `json`
- `manifest` (versioned contract)
- `storybook` (auto-generated `*.stories.tsx`, manifest-driven)

Storybook baseline:
- `renderer-manifest` ✅ implemented
- `renderer-storybook` ✅ implemented
- example Storybook pipeline ✅ implemented
- docs app coverage for manifest/storybook ✅ implemented

Current Storybook UX baseline:
- default Storybook light shell (no custom manager chrome theme)
- typography specimen supports value/spec toggle
- vertical rhythm grid overlay supports selectable px spacing
- typography text-box trim toggle is available for leading inspection

## 3) Repo map (high-value only)

- `packages/artx-cli/` (Rust workspace)
  - `crates/core` — domain model, resolver, expression parser/eval, handlers, ports
  - `crates/cli` — command orchestration (`build`, `validate`, `clean`, `convert`, `generate`, `init`)
  - `crates/parser` — JSON/YAML inbound adapter (`TokenSource`)
  - `crates/generator` — preset/scale generation
  - `crates/renderer/css`
  - `crates/renderer/scss`
  - `crates/renderer/js`
  - `crates/renderer/json`
  - `crates/renderer/manifest`
  - `crates/renderer/storybook`
- `examples/storybook/` — reference consumer app for generated CSS + manifest (+ storybook format)
- `docs/` — Astro/Starlight docs app
- `packages/artx-create/` — scaffolder CLI + templates
- `.prompt/` — active planning context for epics

## 4) Architecture model (must preserve)

Hexagonal architecture:
- inbound adapters produce token registries (`TokenSource`)
- core processes source-agnostically
- outbound adapters render (`TokenRenderer`)

Canonical pipeline:

`parse -> resolve_aliases -> evaluate_expressions -> process -> render -> file sink`

Ports in `core/src/ports/`:
- `TokenSource` (inbound)
- `TokenRenderer` (outbound)
- `TokenSink` / `TokenPublish` / `TokenReport` (stubs/future)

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

Rust CLI/rendering:
- `packages/artx-cli/crates/cli/src/output.rs`
- `packages/artx-cli/crates/cli/src/main.rs`
- `packages/artx-cli/crates/cli/src/commands/build.rs`
- `packages/artx-cli/crates/renderer/manifest/src/{lib.rs,builder.rs,schema.rs,wcag.rs}`
- `packages/artx-cli/crates/renderer/storybook/src/lib.rs`
- `packages/artx-cli/crates/core/src/ports/renderer.rs`

Docs app:
- `docs/src/content/docs/adapters/{renderer,manifest-renderer,storybook-renderer}.mdx`
- `docs/src/content/docs/cli/{commands,configuration,output-formats}.mdx`
- `docs/src/content/docs/examples/storybook.mdx`
- `docs/astro.config.mjs` (sidebar navigation)

Planning context:
- `.prompt/onboarding.md`
- `.prompt/knowledge/README.md`
- `.prompt/knowledge/architecture/03-cli-runtime-flow.md`
- `.prompt/knowledge/architecture/05-adapters-and-contracts.md`
- `.prompt/knowledge/plans/plan-documentation.md`
- `.prompt/knowledge/plans/implementation-tracker.md`

## 8) Validation commands (fast path)

```sh
# Rust
cd packages/artx-cli
cargo test -p artx-cli -p renderer-storybook

# docs app
pnpm --filter docs build

# Storybook format generation smoke test
cd examples/storybook
pnpm artx:build
```

## 9) Known pitfalls / gotchas

- If CLI accepts a new format in `output.rs`, keep clap parser in `main.rs` in sync.
- Storybook generated output assumes manifest exists; include both formats in config:
  - `formats: [css, manifest, storybook]`
- Keep docs aligned with implementation status; `renderer-storybook` is current
  state, not future work.
- CI node cache setup can fail if lockfiles are intentionally untracked; avoid
  cache-dependency assumptions that require absent files.

## 10) Release and CI

- Main CI: `.github/workflows/ci.yml`
- Release workflow: `.github/workflows/release.yml`
- Tagging `v*` triggers release build/publish flow.

# Plan — Figma → DTCG Normalization & Unified Breakpoint Resolution

> **Status:** Active plan (next refactor)
> **Created:** 2026-08-24
> **Owner:** Core maintainers
> **Supersedes:** "Phase 10 (planning)" in the roadmap; the deferred CLI backlog
> items (DTCG nested-serialization dedup, dead-code cleanup, `build_domain`
> shadowing) remain optional and are out of scope here.

## 1. Problem

The Figma inbound adapter (`artx-adapter-tokens-figma`) and the DTCG file adapter
(`artx-adapter-tokens-file`) are **not equivalent** at the pipeline level:

- **DTCG file path** — `source.type: file` with a `resolver:` document
  (`*.resolver.json`, DTCG 2025.10). `resolver::resolve_responsive` composes a
  base set plus per-viewport override files (`*.vp-N-*.json`), each tagged with
  a `viewport` modifier context. This yields per-viewport scoped tokens, and
  `build/viewport.rs` + the CSS renderer turn them into `@media (min-width: …)`
  blocks. The result is the responsive `typography.css` in
  `examples/storybook-dtcg/build/typography/css/typography.css`
  (`--ds-fluid-*-vpl/vpm/vps/…` + media queries).
- **Figma path** — `fetch_and_transform` returns a **single flat
  `TokenRegistry`**. With `breakpoints_from` set, `build_responsive_tokens`
  fans out one token _per Figma mode_ tagged `scope = <breakpoint>`. This is a
  **mode-based fan-out, not a resolver-based composition**: it never produces a
  `resolver.json` + per-viewport override files, and it does **not** flow
  through `resolver::resolve_responsive`.

Two concrete gaps fall out of this:

1. **No on-disk DTCG schema files from Figma.** The adapter returns an in-memory
   `TokenRegistry` only. There is no `src/tokens/*.json` equivalent, so nothing
   exists for documentation or reuse.
2. **Breakpoint resolution is not unified.** The DTCG path resolves breakpoints
   via the resolver document + `viewport_modifier`; the Figma path resolves them
   via mode fan-out. Same intent, two mechanisms.

A downstream symptom: the Figma examples (`storybook-figma`,
`storybook-figma-foundation`) have **no committed `build/`** because they need
`FIGMA_PAT`, so the manifest the Storybook stories import
(`@build/<domain>/manifest/<domain>.manifest.json`) is missing and the stories
render empty. `examples/storybook-dtcg` is the only example where "types and
colors show in Storybook", because it is the only one with a committed
`build/`.

## 2. Goal

Make the Figma adapter a **true drop-in for the file adapter** by normalizing
Figma variables into **on-disk DTCG schema files** and then running the
_existing_ DTCG pipeline (resolver → resolve → render) over them. One
breakpoint-resolution mechanism (the DTCG resolver) serves both sources. The
Storybook specimen UI (custom addons) becomes the default, not an exception.

End-to-end Figma flow becomes:

```text
Figma REST API
   -> inbound adapter (tokens-figma): fetch + normalize -> DTCG schema files
   -> OUTBOUND DTCG-materialization adapter: write resolver.json + per-viewport
      override files + a base breakpoints file into the tokens directory
   -> INBOUND DTCG resolver (resolve_responsive): read those files back,
      compose per-viewport, exactly as the file path does
   -> resolve / evaluate / render (css, manifest, storybook, …) — unchanged
```

## 3. Confirmed decisions

1. **Two-stage build.** `artx build` for a Figma domain: (a) fetch the API and
   emit DTCG schema files into the domain's `source` token directory, then
   (b) run the normal DTCG resolver pipeline over the emitted files.
2. **New outbound adapter** materializes the DTCG files. Per the guardrail
   "all I/O through adapters / CLI is the only composition root", the write
   lives in a new `artx-adapter-render-dtcg` crate behind an outbound port,
   orchestrated by the CLI — **not** inside the `tokens-figma` inbound adapter,
   which stays free of filesystem writes beyond the API fetch.
3. **Migrate to the resolver-based flow.** `breakpoints_from` mode-fan-out is
   **removed outright** (not deprecated) — `breakpoints_from` and `responsive_mode`
   are dropped from config. `examples/storybook-figma-foundation` is migrated to
   emit + consume a resolver document like `storybook-dtcg`. Figma and manual
   token workflows must be behaviorally identical downstream.
4. **Secrets** in `.figma/api.md` are test credentials — no action required.
5. **Custom specimen addons are the default.** `artx-create` scaffolds the
   `.storybook/ui` specimen components + the `addons` list in every generated
   project, and the Figma examples get a committed `build/` (recorded Figma
   response fixture) so manifests/stories render without a live PAT.

**Resolved decisions (2026-08-24):**

- Default `tokens_dir` for a Figma domain: `<domain>/src/tokens/<domain>/`
  (mirrors `examples/storybook-dtcg`'s `src/tokens/<domain>/`).
- `breakpoints_from` / `responsive_mode`: **removed outright**, not deprecated.
  No Figma-specific breakpoint path may remain — the resolver is the single
  mechanism for both `file` and `figma` sources.

## 4. Design

### 4.1 New outbound port — `DtcgWriter`

Add to `artx-port-outbound`:

```rust
/// Outbound port — materialize a token registry as on-disk DTCG schema files.
pub trait DtcgWriter: Send + Sync {
     /// Write a registry as a resolver document + per-viewport override files
     /// (+ a base breakpoints file when responsive) into `dir`.
     fn write_responsive(
          &self,
          dir: &std::path::Path,
          registry: &TokenRegistry,
          viewports: &[String],
     ) -> anyhow::Result<Vec<std::path::PathBuf>>;
    fn name(&self) -> &'static str;
}
```

New crate `artx-adapter-render-dtcg` implements `DtcgWriter` (writes JSON/YAML
to disk via the existing `FileSink` or `std::fs`). Registration happens in
`crates/cli/src/container.rs` alongside the other renderers, and the new crate
is added to the workspace `members` list in
`packages/artx-cli/Cargo.toml`.

Boundary check: `artx-adapter-render-dtcg` depends only on
`artx-port-outbound` + `artx-domain-tokens`. It is an outbound renderer/sink,
not a source — no adapter→adapter edge.

### 4.2 Figma adapter: fetch → DTCG emission

- `tokens-figma` keeps its transport + normalization (type/scope mapping, name
  normalization, alias→reference, mode selection) — unchanged.
- The **responsive fan-out** (`build_responsive_tokens`, `breakpoints_from`,
  `responsive_mode`) is **replaced** by DTCG file emission. The adapter's job
  ends at a normalized `TokenRegistry`; a new CLI stage converts that registry
  into resolver + override files via the `DtcgWriter`.
- Per-viewport values (from Figma modes / `breakpoints_from`) are emitted as
  separate override files mirroring `storybook-dtcg`:
  `resolver.json` + `vp-0-base.json` … `vp-N-<label>.json`.
- `types` (scope → domain-type mapping) stays — it drives which variables are
  emitted and their DTCG `$type`.

### 4.3 CLI orchestration — `build/source.rs` two-stage

`source::ingest` for `SourceType::Figma` becomes:

1. **Fetch + normalize** → in-memory `TokenRegistry` (existing
   `fetch_and_transform`).
2. **Materialize** → call the `DtcgWriter` to write the resolver + override +
   breakpoints files into `domain.source.config`/`resolver` directory (a
   new field, e.g. `source.figma.tokens_dir`, defaulting to a conventional
   path under the domain).
3. **Re-ingest as file** → route the emitted domain through
   `resolver::resolve_responsive` (the same branch `parse_domain_source` already
   uses), so breakpoint resolution, viewport ordering, and rendering are
   identical to the file path.

This keeps `build/mod.rs::build_domain`'s stage list intact:
**generate → ingest → resolve → context → handlers → render**, with the Figma
domain's ingest stage now doing fetch+materialize+re-ingest.

### 4.4 Config changes (`crates/cli/src/config.rs`)

- `FigmaSourceConfig`: add `tokens_dir: Option<String>` (where DTCG files are
  written). **Remove `breakpoints_from` and `responsive_mode` outright** — the
  resolver flow replaces mode-fan-out. `mode_map` / `mode` / `types` remain.
- `RawFigmaSource`: drop the two fields; `resolve_domain` stops wiring them.
- `schemas/config.schema.json`: add `tokens_dir`, drop `breakpoints_from` /
  `responsive_mode`.
- `artx validate` for Figma domains: still does a live fetch + type/scope
  validation; add a check that `tokens_dir` is writable.

**Behavioral goal — Figma and manual token workflows are identical.** After this
work a `source.type: figma` domain is indistinguishable downstream from a
`source.type: file` domain: both materialize DTCG schema files and resolve
breakpoints through `resolver::resolve_responsive`. The only difference is that
the Figma domain additionally fetches + normalizes from the API first. There is
no Figma-specific breakpoint or naming path.

### 4.5 Storybook default (custom addons)

- `packages/artx-create` templates: scaffold `.storybook/ui/{TypeSpecimen,
 ColorPalette,SpacingScale}` + the `addons` list + `preview.tsx` globals
  (`typographySpec`, `typographyTextBox`) in every generated project.
- Commit a `build/` for the Figma examples using a **recorded Figma response
  fixture** (check in a `fixtures/` response JSON) so `pnpm artx:build` and the
  Storybook stories render types/colors/spacing without a live `FIGMA_PAT`.
  Add a CI job that builds the Figma examples against the fixture.
- Confirm `render-storybook` continues to emit manifest-driven stories; the
  specimen UI (`.storybook/ui`) is what makes types/colors visible, and it
  consumes the manifest — so a committed `build/` + default scaffold is what
  closes the "only works in the dtcg example" gap.

## 5. Work items

| #   | Item                                                                                                                       | Crate / path                                             | Status |
| --- | -------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------- | ------ |
| 1   | Add `DtcgWriter` outbound port                                                                                             | `crates/ports/outbound/src/lib.rs`                       | ⬜     |
| 2   | Implement `artx-adapter-render-dtcg` (resolver + per-viewport override + breakpoints emission)                             | `crates/adapters/outbound/render-dtcg/`                  | ⬜     |
| 3   | Register `DtcgWriter` in container; add crate to workspace `members`                                                       | `crates/cli/src/container.rs`, `Cargo.toml`              | ⬜     |
| 4   | Two-stage `source::ingest` for Figma (fetch → materialize → re-ingest)                                                     | `crates/cli/src/commands/build/source.rs`                | ⬜     |
| 5   | Config: add `tokens_dir`, **remove** `breakpoints_from`/`responsive_mode`                                                  | `crates/cli/src/config.rs`, `schemas/config.schema.json` | ⬜     |
| 6   | Remove Figma mode-fan-out (`build_responsive_tokens`, responsive scope tagging)                                            | `crates/adapters/inbound/tokens-figma/src/transform.rs`  | ⬜     |
| 7   | Migrate `examples/storybook-figma-foundation` to resolver flow + commit `build/`                                           | `examples/storybook-figma-foundation/`                   | ⬜     |
| 8   | Recorded Figma response fixture + CI build for Figma examples                                                              | `examples/**/fixtures/`, `.github/workflows/ci.yml`      | ⬜     |
| 9   | `artx-create` scaffold default `.storybook/ui` + addons + preview globals                                                  | `packages/artx-create/`                                  | ⬜     |
| 10  | `artx validate` Figma branch: add `tokens_dir` writability check                                                           | `crates/cli/src/commands/validate.rs`                    | ⬜     |
| 11  | Docs: update `adapters/figma.mdx`, `architecture/viewport-model.mdx`, `tokens/dtcg.mdx` for the two-stage flow             | `docs/src/content/docs/`                                 | ⬜     |
| 12  | Tests: DTCG emission parity (Figma output == DTCG output for same inputs); resolver re-ingest; fixture-based example build | across crates + `tests/`                                 | ⬜     |

## 6. Invariants to hold

- **Hexagonal boundaries unchanged.** New outbound crate depends only on
  `artx-port-outbound` + `artx-domain-tokens`. No adapter→adapter edge.
- **`tokens-figma` stays I/O-light** — transport only; no filesystem writes
  beyond the API fetch.
- **One breakpoint-resolution mechanism.** After this work, both `file` and
  `figma` domains resolve breakpoints through `resolver::resolve_responsive`.
  No dual path remains.
- **Byte-stable output** — the emitted DTCG files, when re-ingested, must
  produce the same CSS as the equivalent hand-authored DTCG files. Guard with
  a parity test (extend `tests/output_parity.rs`).
- **Domains zero-dependency; ports contracts-only; CLI sole composition root.**
- Keep `.prompt` docs in sync as items land.

## 7. Definition of done

- `artx build <figma-domain>` emits DTCG schema files and produces responsive
  CSS with `@media` blocks identical in shape to the file path.
- `examples/storybook-figma-foundation` builds from a recorded fixture (no live
  PAT), has a committed `build/`, and its Storybook stories render types,
  colors, and spacing.
- `artx create` generates a project whose Storybook shows types/colors out of
  the box (specimen addons default).
- `cargo test --workspace` green; `pnpm lint` clean; CI builds the Figma
  examples from the fixture.

## 8. Resolved decisions

- **`tokens_dir` default:** `<domain>/src/tokens/<domain>/` (mirrors
  `examples/storybook-dtcg/src/tokens/<domain>/`).
- **`breakpoints_from` / `responsive_mode`:** removed outright. The Figma and
  manual-token workflows must behave identically downstream; there is no
  Figma-specific breakpoint or naming path.
- **Secrets** in `.figma/api.md` are test credentials — no action required.

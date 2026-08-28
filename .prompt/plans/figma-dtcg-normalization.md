# Plan — Figma → DTCG Normalization & Unified Breakpoint Resolution

> **Status:** Active plan (**revised 2026-08-27**: real Figma API only — all
> fixture implementations removed; work now proceeds in the six steps below;
> **2026-08-28**: step 3 landed — DTCG file-shape parity with storybook-dtcg;
> `examples/storybook-figma-foundation` **consolidated into
> `examples/storybook-figma` and deleted** — all example work below targets
> storybook-figma; the naming-agnostic **viewport axis** config layer landed in
> `crates/cli/src/config.rs` (consumer wiring = next session, tracked in
> `.prompt/active-task.md`). All 2026-08-24→28 work is **committed to
> `origin/main`**.)
> **Created:** 2026-08-24 · **Revised:** 2026-08-27
> **Owner:** Core maintainers

## 1. Problem (unchanged)

The Figma inbound adapter and the DTCG file adapter are **not equivalent** at
the pipeline level:

- **DTCG file path** — `resolver::resolve_responsive` composes a base set plus
  per-viewport override files, yielding scope-tagged tokens that `build/` + the
  CSS renderer turn into `@media (min-width: …)` blocks (the responsive
  `typography.css` in `examples/storybook-dtcg/build/`).
- **Figma path** — fetch returns a **single-mode flat `TokenRegistry`**; the
  two-stage materialize → re-ingest landed 2026-08-24, but the registry is
  base-only (one token per variable at the default/selected mode), so only a
  `base.json` is emitted — **no responsive output, no `@media`.**

## 2. Goal (restated 2026-08-27)

Finish the Figma adapter so that a `source.type: figma` domain, fetched from
the **real Figma API** (PAT via `pat_env`; no offline/fixture path), normalizes
variables and renders **DTCG schema JSON equal to `examples/storybook-dtcg`**'s
hand-authored set (`<name>.resolver.json` + `<name>.vp-N-<label>.json` files),
and the CSS renderer resolves **responsive CSS with `@media` queries exactly the
same way** as that example. One breakpoint-resolution mechanism
(`resolver::resolve_responsive`) serves both `file` and `figma` sources.

## 3. Confirmed decisions

From the original plan (2026-08-24): two-stage build; new outbound
`artx-adapter-render-dtcg` behind the `DtcgWriter` port; `breakpoints_from` /
`responsive_mode` removed outright (resolver is the single mechanism); Figma and
manual token workflows are behaviorally identical downstream.

**Revised decisions (2026-08-27):**

1. **Real Figma API only — all fixture implementations removed.** The
   `source.figma.fixture` config field (present in the JSON schema, example
   config, and CI), the recorded response file under the Figma examples'
   `src/fixtures/`, and the fixture-driven CI path are **gone**. A `figma`
   domain always performs a live fetch; builds need `FIGMA_PAT` (or whatever
   `pat_env` names). Scope note: Rust _unit tests_ keep their inline JSON
   payload strings (test data, not a build path), and _committed generated
   artifacts_ (`src/tokens/**`, `build/`) are allowed — that is exactly the
   `examples/storybook-dtcg` precedent and is how committed builds render in
   Storybook without a PAT at dev time.
2. **Multi-mode semantics (no new config fields).** A multi-mode Figma
   collection with **no** `mode:` selection is interpreted as a **viewport
   axis**: the default mode yields the base values (`scope = None`) and each
   additional mode yields one scope-tagged token (`scope = <canonical name via
`mode_map``). A collection whose domain **sets** `mode:` (e.g. colors
   light/dark) transforms statically at that theme, as today. Single-mode
   collections are always static. The resolver model carries one modifier axis
   (viewport), so a multi-mode collection _without_ `mode` can only mean
   viewports.
3. **Materialized file shape mirrors `examples/storybook-dtcg`.** The writer
   emits `<name>.vp-0-base.json` (base = smallest/default viewport values),
   one `<name>.vp-N-<label>.json` override file per additional viewport (N
   ordered by breakpoint size), and `<name>.resolver.json` with
   `sets.base → vp-0-base`, `modifiers.viewport.default = <smallest>` (empty
   context — base carries it), one `$ref` per additional viewport, and
   `resolutionOrder: [#/sets/base, #/modifiers/viewport]`. Re-ingest then goes
   through the same resolver path a `file` source uses.
4. **Breakpoint contract fix.** The 2026-08-24 change made
   `viewport::load_breakpoints` read only project-wide `settings.breakpoints`,
   which **silently regressed per-domain `source.breakpoints`** — and
   `examples/storybook-dtcg` uses exactly that, so a fresh build of the parity
   reference emits zero `@media` blocks. Restore precedence:
   `settings.breakpoints` file → domain `source.breakpoints` file →
   `generate.breakpoints`. The Figma example uses project-wide
   `settings.breakpoints` pointing at its (committed, materialized-from-Figma)
   breakpoints file.

## 4. Design notes (from the original plan, still valid)

- `DtcgWriter` port + `artx-adapter-render-dtcg`: depends only on
  `artx-port-outbound` + `artx-domain-tokens`; registered in the CLI container.
- `tokens-figma` stays transport + normalization only (I/O-light); the CLI's
  two-stage `source::ingest` orchestrates fetch → materialize → re-ingest.
- Responsive axis values (viewport labels, ordering) come from the breakpoint
  contract (decision 4), never per-domain token definitions.

## 5. Steps (step-by-step tracker)

| #   | Step                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | Scope                                                                                                                | Status                                                             |
| --- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| 1   | **Remove all fixture implementations** — drop `fixture` from `schemas/config.schema.json`; remove the four `fixture:` lines + fixture prose from `examples/storybook-figma-foundation/artx.config.yaml`; delete `examples/storybook-figma-foundation/src/fixtures/`; rewrite that example's README (live API + `FIGMA_PAT` required); gate the CI `build-storybook-figma` job on a `FIGMA_PAT` secret (skips cleanly when absent); sync `.prompt/*`.                                                                                                                                                                                                                       | schema, example, CI, docs                                                                                            | ✅ 2026-08-27 (this pass)                                          |
| 2   | **Responsive Figma transform** — in `tokens-figma` transform: multi-mode collection with no `mode:` → base token (default mode, `scope = None`) + one scope-tagged token per additional mode (`scope` = canonical name); `mode:` set → static single-theme transform (today's behavior). Update `fetch_and_transform` accordingly; keep the public multi-_theme_ helpers (`transform_all_modes`) for future one-domain-per-theme use, unwired. Tests: theme vs viewport discrimination via `mode`; deterministic ordering.                                                                                                                                                 | `crates/adapters/inbound/tokens-figma/src/transform.rs`, `lib.rs`                                                    | ✅ 2026-08-27 (engine + order plumbing; verified)                  |
| 3   | **DTCG file-shape parity with `storybook-dtcg`** — extend `write_responsive` to take the domain file name; emit `<name>.vp-0-base.json`, `<name>.vp-N-<label>.json` (N by breakpoint order), `<name>.resolver.json` per decision 3; re-ingest via the resolver path (same branch `file` sources use). Parity test: a registry mirroring storybook-dtcg typography emits files structurally equal to the committed ones (golden-file / re-ingest equivalence; extend `crates/cli/tests/output_parity.rs`).                                                                                                                                                                  | `crates/adapters/outbound/render-dtcg/`, `crates/cli/src/commands/build/source.rs`                                   | ✅ 2026-08-28 (parity test in `output_parity.rs`; workspace 209/0) |
| 4   | **Breakpoint contract + wire the Figma example end-to-end** — restore `source.breakpoints` fallback in `load_breakpoints` (✅ 2026-08-27, fixes the storybook-dtcg regression); point `examples/storybook-figma` (the consolidated example — foundation deleted 2026-08-28, its four domain blocks recovered from git) at project-wide `settings.breakpoints` + the new `settings.viewports` axis; run a **live** build with `FIGMA_PAT`; verify typography/spacing CSS contain `@media` blocks derived from the Figma breakpoint values; commit materialized `src/tokens/**` (generated `build/` is gitignored) so Storybook renders types/colors/spacing offline in dev. | `crates/cli/src/commands/build/{viewport,mod}.rs`, example config + artifacts, CI job (real run when secret present) | ⬜ next (config layer ✅ 2026-08-28)                               |
| 5   | **Docs + prompt sync** — `docs/adapters/figma.mdx` (two-stage flow, live API only, mode semantics, no fixture); `docs/architecture/viewport-model.mdx` + `docs/tokens/dtcg.mdx` (one resolver mechanism for both sources); final `.prompt/*` sync.                                                                                                                                                                                                                                                                                                                                                                                                                         | `docs/src/content/docs/`, `.prompt/`                                                                                 | ⬜                                                                 |
| 6   | **`artx-create` scaffold defaults** — generated projects get `.storybook/ui/{TypeSpecimen,ColorPalette,SpacingScale}` + the `addons` list + preview globals so Storybook shows types/colors out of the box.                                                                                                                                                                                                                                                                                                                                                                                                                                                                | `packages/artx-create/`                                                                                              | ⬜                                                                 |

Previously landed (all committed to `origin/main`, 2026-08-28): 2026-08-24 —
`DtcgWriter` port; `artx-adapter-render-dtcg`; container registration +
workspace member; two-stage Figma ingest (static path proven by round-trip
tests); `tokens_dir` config + removal of `breakpoints_from`/
`responsive_mode`; `validate` `tokens_dir` writability check. 2026-08-27 —
fixture implementation removal (step 1); responsive Figma transform +
breakpoint-order plumbing into build/ingest/validate/render (step 2);
breakpoint-contract regression fix (`load_breakpoints` per-domain
fallback). 2026-08-28 — `DtcgWriter::write_responsive` gains the domain
file name; writer emits `<name>.vp-0-base.json` (static tokens + first
viewport, viewport wins) / `<name>.vp-N-<viewport>.json` (N ≥ 1) /
`<name>.resolver.json` (default = smallest, empty context); re-ingest
reads the named files; in-process file-shape + re-ingest parity test
against `examples/storybook-dtcg` typography in `crates/cli/tests/output_parity.rs`
(step 3).

## 6. Invariants to hold

- **Hexagonal boundaries unchanged.** `artx-adapter-render-dtcg` depends only
  on ports + domain; no adapter→adapter edge. `tokens-figma` stays I/O-light
  (transport only).
- **One breakpoint-resolution mechanism.** Both `file` and `figma` domains
  resolve through `resolver::resolve_responsive`; no dual path, no
  Figma-specific breakpoint or naming logic.
- **Breakpoint contract is project-wide.** `settings.breakpoints` (or the
  restored per-domain fallback) is the single source of viewport names + pixel
  thresholds for every domain; `@media` min-widths come only from it. The new
  **viewport axis** (`settings.viewports`, `crates/cli/src/config.rs`) layers on
  top of it: an ordered stop list is the single source of _order + canonical
  names_ (position = identity; stop 0 = base, never a media query; source values
  beat `min_width` literals), opt-in per project — no axis = legacy px-sorted
  contract behavior, byte-identical.
- **Byte-stable, source-agnostic downstream.** Given the same registry, the
  emitted DTCG files and CSS are deterministic and identical to the `file`
  path's; guarded by parity tests.
- **No fixture/offline build path anywhere** in config, schema, adapters,
  examples, or CI (decision 1).
- Keep `.prompt` docs in sync as steps land.

## 7. Definition of done (revised)

- `artx build <figma-domain>` **with a live `FIGMA_PAT`** fetches, normalizes,
  and writes DTCG schema files shaped like `examples/storybook-dtcg`'s, then
  renders responsive CSS with `@media` blocks identical in shape to that
  example's.
- `examples/storybook-dtcg` still builds its responsive `@media` CSS (regression
  fixed); a fresh build of it matches its committed output in shape.
- `examples/storybook-figma` (the consolidated Figma example) has **committed**
  materialized `src/tokens/**` (from a real-API run; generated `build/` is
  gitignored + reproducible) and its Storybook stories render types, colors,
  and spacing without a PAT at dev time.
- No `fixture` references remain in schema, examples, CI, or docs.
- `cargo test --workspace` green; `pnpm lint` clean; CI Figma job runs when a
  `FIGMA_PAT` secret is configured.

## 8. Deferred (unchanged)

CLI backlog (DTCG nested-serialization dedup, dead-code cleanup), typography
ergonomics, shared bare overlay primitives, additional framework render targets.

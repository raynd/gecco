# Active Task & Roadmap

> **Status:** 2026-08-28 — Figma → DTCG normalization **steps 1–3 complete**
> (fixture removal, responsive Figma transform + order plumbing, DTCG
> file-shape parity); `storybook-figma-foundation` **consolidated into
> `examples/storybook-figma` (deleted)**; the naming-agnostic **viewport axis**
> config layer landed in `config.rs`. Full design + step tracker:
> `plans/figma-dtcg-normalization.md`. **All work is committed + pushed to
> `origin/main`** — resume at the checkpoint below.

## ⚠️ RESUME CHECKPOINT (2026-08-28, end of fourth session)

**Workspace state: GREEN + COMMITTED.** `cargo check --workspace` clean;
`cargo test -p artx-cli` all green (20 lib / 4 build-integration /
9 output-parity); `cargo doc` warning-free. Everything from sessions 1–4 is in
one chore commit on `origin/main`. Intentionally **not** committed: `.notes/*`

- `NEXT_STEPS.md` (personal strategy memos — decide whether to gitignore or
  commit; they are the only untracked items left).

### Completed this session (verified)

1. **Naming-agnostic viewport axis — CONFIG LAYER** (`crates/cli/src/config.rs`):
   `Viewport { names, min_width }` + `ViewportScale { stops }` (position =
   identity; `resolve(name) → usize`, `canonical(i)` = names[0], `labels()`);
   parses `settings.viewports` with validation (≥ 1 name per stop; a name
   claimed by two stops = config error); the dead `viewport_order` field is
   retired; an empty/absent scale = no axis → **legacy behavior, opt-in**.
   Unit tests in `config.rs`.
   ⚠️ **The consumer wiring is NOT done** — `viewports` currently parses but
   nothing consumes it. The docs (`architecture/viewport-model.mdx`,
   `cli/configuration.mdx`, `adapters/figma.mdx`) already describe the finished
   semantics — **treat them as the spec to implement** (N1 below).
2. **`examples/storybook-figma-foundation` deleted** — consolidated into
   `examples/storybook-figma`. Its exact config is recoverable:
   `git show 527819b:examples/storybook-figma-foundation/artx.config.yaml`
   (four domain blocks; drop the no-op `breakpoints_from:` lines — that field
   was never implemented in code). CI job + docs retargeted to storybook-figma.
3. **Docs synced** — `viewport-model.mdx` rewritten around the axis; `figma.mdx`
   Example = all-Figma storybook-figma + mixed-naming note; `configuration.mdx`
   documents `settings.viewports`. The builder.rs rustdoc warning is fixed. Dead
   `resolve_viewport_order` deleted (closes that backlog item).

### NEXT SESSION — exact work list (in order)

**N1. Axis consumer wiring (~4 files, the core):**

- `crates/cli/src/commands/build/viewport.rs`:
  - `load_breakpoints`: missing project-wide file → warn + empty map (graceful
    fresh-clone — the breakpoints domain materializes it mid-build in a
    non-deterministic order); an invalid-but-present file still errors. Funnel
    all three sources (settings file / per-domain file / `generate.breakpoints`)
    through a new `apply_axis(scale, map)`: keys → canonical stop labels
    (unclaimed names: warn + drop); stops ≥ 1 filled from `min_width` when no
    source value (a non-length literal = hard error — check via
    `parse_length_value(v) == f64::MAX`); stop 0's entry is kept but inert
    (renderers only query stops ≥ 1 via `viewports.iter().skip(1)`); no axis →
    map unchanged.
  - New `normalize_scopes(&mut TokenRegistry, scale, domain_label)`: every
    responsive scope must `scale.resolve(...)`; unclaimed → hard error naming
    the domain + token path + scope. Test with `ResolvedToken { path, name,
token_type, value: TokenValue::Dimension(…), scope, description }` (pattern:
    `source.rs::tests::resolved`). Call it from `build_domain` after ingest,
    only when the axis is present.
- `crates/cli/src/commands/build/mod.rs` (`build_domain`, L~96): replace
  `project_viewport_order(&breakpoints)` with a ternary — axis present →
  `scale.labels()`, else the legacy px-sort. **That one ternary flows into**
  materialize order, re-ingest cascade, and `context.viewports` (the existing
  `viewport_order` parameter plumbing). Then add a post-context warning: for
  each stop ≥ 1 with projected responsive tokens (compare
  `RenderScope::Responsive { viewport }` vs the canonical label) but no
  `context.breakpoints` entry → eprintln (stop index, label, fix hint).
- `crates/cli/src/commands/validate.rs` (L~137): same ternary as mod.rs.
- **Acceptance:** `cargo test --workspace` green; a source whose names differ
  from the axis (e.g. Figma modes `vps/vpxs/…` vs contract `sm/md/…`) yields
  correctly ordered, suffixed output; **no axis ⇒ byte-identical to today**
  (the opt-in promise).

**N2. JSON schema** (`schemas/config.schema.json`): settings — add `viewports`
(array of `{ names: [viewportName] minItems 1 unique, min_width?: lengthString }`;
add the definition) and `breakpoints` (string — check whether it is already
present; the Rust field predates this session); remove `viewport_order` (the
settings definition has `additionalProperties: false`).

**N3. Example configs:**

- `examples/storybook-figma/artx.config.yaml` — rewrite with the four
  foundation domains (recover via the `git show` command above; drop
  `breakpoints_from`), plus:

  ```yaml
  settings:
    prefix: "ds"
    output: ./build
    viewports: # ordered small → large; stop 0 = base, never a media query
      - names: [vpxs] # implicit base — file values are monotonic (18 < 24 < 30 < 36 < 40)
      - names: [vps, sm] # ← if the file actually pairs vpxs with sm, swap the first two stops
        min_width: "576px" # literals = fallback while the materialized breakpoints file is absent
      - names: [vpm, md]
        min_width: "768px"
      - names: [vpl, lg]
        min_width: "1024px"
      - names: [vpxl, xl]
        min_width: "1440px"
    breakpoints: ./src/tokens/breakpoints/breakpoints.vp-0-base.json # materialized by the breakpoints domain
  ```

  **Pending user confirmation:** the `vpxs` = implicit-base reading (their
  title values are strictly monotonic across vpxs→vpxl, making vpxs the natural
  base; their "this value is never 0" rule is satisfied — stop 0 carries no
  literal). Then delete the hand-written `src/tokens/{typography,spacing,breakpoints}/`
  (figma materialization replaces them — same dirs + file-name pattern).

- `examples/storybook-modular-scale/artx.config.yaml` — add a 6-stop axis
  matching its generate viewports: `[vps] / [vpxs, xs] / [vpm, md] /
[vpl, lg] / [vpxl, xl] / [vpxxl, xxl]` (values come from its committed
  `tokens/breakpoints/breakpoints.json`; no literals needed).
- Trim the dead `@components` + `@headless` aliases from **both** examples'
  `.storybook/main.ts` (those `src/` dirs were removed by the user's addons
  extraction on 2026-08-27/28).

**N4. User action — live build (needs a real PAT):**
`cd examples/storybook-figma && FIGMA_PAT=... pnpm artx:build`; inspect the
typography/spacing CSS for `@media` blocks + the materialized files, then
**commit** the generated `src/tokens/**` (CI's offline Storybook render + the
committed-artifacts DoD depend on it). Note: generated `build/` stays
gitignored — never "committed build/" wording (root `.gitignore`: `**/build/`).

**N5. Then S2 — the addons package:** extract the shared `.storybook/ui`
specimens + foundation stories into a `@raynd/artx-storybook-addons` workspace
package consumed by all three examples; each example converges to config +
tokens + minimal storybook glue (~15 files).

---

## Roadmap

### ✅ Complete

| Milestone                                                                                                                                                                                                                                                                                     | Done                                                     |
| --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------- |
| Hexagonal restructure (ports + adapters, `artx-<layer>-<role>-<subject>` naming)                                                                                                                                                                                                              | 2026-06-30                                               |
| Component domain (`artx-domain-components`, JSON inbound, React + Handlebars renderers, `artx component`)                                                                                                                                                                                     | 2026-07-31                                               |
| Verification + docs IA migration (45+ pages, crate naming)                                                                                                                                                                                                                                    | 2026-08-11                                               |
| Storybook UX + specimen instrumentation (default light shell, value/spec toggle, grid overlay, trim toggle)                                                                                                                                                                                   | 2026-07-10                                               |
| Figma → DTCG integration (client, type mapping, alias resolution, per-mode)                                                                                                                                                                                                                   | 2026-08-18                                               |
| Multi-domain Figma foundation (agnostic discovery, responsive fan-out)                                                                                                                                                                                                                        | 2026-08-18                                               |
| CLI `build.rs` split + cross-command de-dup + §6.9 `run_configured` helper                                                                                                                                                                                                                    | 2026-08-24                                               |
| Website cleanup (removed `artx-website`; `docs/` is single source of truth)                                                                                                                                                                                                                   | 2026-08-18                                               |
| Figma → DTCG core: `DtcgWriter` port + `artx-adapter-render-dtcg`, two-stage Figma ingest (static path), `tokens_dir` config, `breakpoints_from`/`responsive_mode` removal, `validate` writability check                                                                                      | 2026-08-24 (committed 2026-08-28)                        |
| **Fixture implementation removal** (plan step 1): `fixture` dropped from schema/example config/CI; example recorded-response file deleted; README + `.prompt/*` synced — real Figma API only                                                                                                  | 2026-08-27 (committed)                                   |
| **Breakpoint-contract regression fixed**: `load_breakpoints` restored per-domain `source.breakpoints` fallback (was the storybook-dtcg no-`@media` bug)                                                                                                                                       | 2026-08-27 (committed)                                   |
| **Responsive Figma transform + order plumbing** (plan step 2): `transform_responsive` fan-out, name-pattern type mapping, transitive resolver cascade, render-css presence guard, breakpoint order plumbed through `build_domain` → ingest / writer / validate / render                       | 2026-08-27 (committed)                                   |
| **DTCG file-shape parity** (plan step 3): `write_responsive` takes the domain name; writer emits `<name>.vp-0-base.json` (static + first viewport) / `<name>.vp-N-<viewport>.json` / `<name>.resolver.json`; named re-ingest; in-process parity test vs committed `storybook-dtcg` typography | 2026-08-28 (committed)                                   |
| **Viewport axis — config layer**: `Settings.viewports` (`ViewportScale`; ordered stops, alias sets, optional `min_width`) parsed + validated in `config.rs`; dead `viewport_order` retired; opt-in (empty = legacy)                                                                           | 2026-08-28 (committed; **consumer wiring pending — N1**) |
| **Example consolidation**: `storybook-figma-foundation` deleted, folded into `examples/storybook-figma`; CI job + docs retargeted (config migration = N3)                                                                                                                                     | 2026-08-28 (committed)                                   |

Test baseline: `cargo check --workspace` clean; `cargo test -p artx-cli` 33/0
(20 lib incl. axis tests, 4 build-integration, 9 output-parity); last full
`cargo test --workspace` run was session three (209/0) — today's delta is the
cli package, re-verified green.

### 🔄 Active

**Figma → DTCG normalization — step tracker (2026-08-27):**

| #   | Step                                                                                                                                                                                                                                                         | Status                                                         |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------- |
| 1   | Remove all fixture implementations (schema, example config + fixtures dir, CI job → gated on `FIGMA_PAT`, README, `.prompt/*`)                                                                                                                               | ✅ done 2026-08-27                                             |
| 2   | **Responsive Figma transform** — multi-mode collection w/o `mode:` → scope-tagged token per mode (viewport axis); `mode:` set → static theme transform; order plumbing into build/ingest/validate/render                                                     | ✅ done 2026-08-27 (verified green; `@media` regression fixed) |
| 3   | DTCG file-shape parity with `storybook-dtcg` — `<name>.vp-0-base.json` / `<name>.vp-N-<label>.json` / `<name>.resolver.json`; base = first viewport; re-ingest via the resolver path; parity tests in `output_parity.rs`                                     | ✅ done 2026-08-28 (workspace 209/0)                           |
| 4   | Wire the Figma example — now **`examples/storybook-figma`** (consolidated; foundation deleted): config = four figma domains + `settings.viewports` axis + project-wide breakpoints; live build with `FIGMA_PAT`; commit materialized `src/tokens/**` (N3/N4) | ⬜ **next**                                                    |
| 5   | Docs sync: `adapters/figma.mdx`, `architecture/viewport-model.mdx` (both ✅ 2026-08-28 — rewritten for the axis + consolidated example), `cli/configuration.mdx` ✅; remaining: `tokens/dtcg.mdx` tail + README wording check                                | ◑ mostly done                                                  |
| 6   | `artx-create` scaffold default `.storybook/ui` + addons + preview globals (superseded in scope by the S2 addons package — N5)                                                                                                                                | ⬜                                                             |

**Viewport axis (separate workstream, 2026-08-28):** config layer ✅ (see
Complete table); consumer wiring = **N1**, schema = N2, example configs = N3 —
exact spec in the RESUME CHECKPOINT above.

### Later (intentionally sparse)

- Deferred CLI backlog (optional, out of scope): DTCG nested-serialization
  dedup, dead-code cleanup behind `#[allow(dead_code)]`, `build_domain`
  cosmetic shadowing. (`resolve_viewport_order` — the one named item — was
  deleted 2026-08-28 with the axis work.)
- Typography ergonomics: validate scale names at generation time, dynamic
  Storybook scale-metadata rendering.
- Shared bare overlay primitive architecture (dialog bar, modal, cookie
  disclaimer, confirm dialog) + Storybook coverage.
- Multi-_theme_ output (one domain per theme) via the existing public
  `transform_all_modes` API — unwired from config today.
- Additional framework code targets (Web Components, Vue, Svelte) as
  `artx-adapter-render-*`; publish/report outbound ports (`TokenPublish`,
  `TokenReport`).

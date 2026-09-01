# Active Task & Roadmap

> **Status:** 2026-08-31 — Figma → DTCG normalization **complete**: live
> round-trip verified in `examples/storybook-figma` (4 domains; 5 `@media`
> blocks at 480/640/768/1024/1440px); breakpoint contract sourced from the
> declared `breakpoints` domain registry (no `settings.breakpoints` pointer).
> Committed as `e3a7cd1` (local main; `origin/main` one behind — user pushes).
> Decisions + invariants: `plans/figma-dtcg-normalization.md` (done, kept for
> reference).

## ⚠️ RESUME CHECKPOINT (2026-08-31, end of session)

**Workspace: GREEN + COMMITTED.** Pre-commit checks (biome lint +
`cargo test --workspace`) green. `examples/storybook-figma` builds need
`FIGMA_PAT` (live API only); the file-based examples build offline.

### Landed since the 2026-08-28 checkpoint (all in `e3a7cd1`)

1. **Axis consumer wiring** (old N1): `apply_axis` + `normalize_scopes`
   (`commands/build/viewport.rs`); order ternary in `build/mod.rs` +
   `validate.rs`; unclaimed-scope hard error; stops-with-tokens-but-no-
   threshold warning; integration test `axis_mirroring_legacy_contract_is_
byte_identical` (opt-in promise: no axis = legacy behavior).
2. **JSON schema** (old N2): `viewports` + `breakpoints` settings in
   `schemas/config.schema.json`; dead `viewport_order` removed.
3. **Example configs** (old N3): `storybook-figma` rewritten (4 figma domains
   - 6-stop axis; hand-written tokens deleted → materialized set committed);
     `storybook-modular-scale` got the 6-stop axis; **all** example configs +
     the four `artx-create` templates stripped of comments (templates keep one
     `# See:` line).
4. **Live build** (old N4): run with a real PAT — breakpoints materialized
   (6 tokens), typography/spacing fanned out per mode, 5 media queries each;
   materialized `src/tokens/**` committed.
5. **In-build breakpoint contract** (user-driven design change, 2026-08-31):
   a declared `breakpoints` domain **is** the project-wide contract —
   `build/mod.rs::load_contract` ingests it up-front (soft-fail on missing
   PAT/fetch → legacy sources), `viewport::load_breakpoints` takes the derived
   name → threshold map with top priority (then `settings.breakpoints` file →
   `source.breakpoints` → `generate.breakpoints`); `validate` shares the same
   contract. Removes the config file pointer + duplicated `min_width` literals
   and makes the contract independent of build order and file staleness.
   `build`/`validate`/`clean` now sort domains (`config.domains` is a HashMap
   — iteration was random per run).
6. **Determinism:** scale-generation ordering fix in `tokens-scale`.

### 2026-09-01 follow-up completion

1. **S2 — Storybook addons package:** extracted `TypeSpecimen`,
   `ColorPalette`, `SpacingScale`, and WCAG logic into the publishable
   `@raynd/artx-storybook-addons` React package. All three examples consume
   its stable component and manifest-type exports; the duplicate local UI
   trees are removed. The package has React 18/19 peers and no Storybook
   runtime dependency.
2. **TypeScript quality boundaries:** modern Storybooks resolve generated
   `@build/*` manifests through TypeScript paths and JSON support, with a
   declaration fallback that keeps editor and CI type checks green before the
   ignored build artifacts exist. Preview configs are now type-checked too.
3. **One linter policy:** replaced example-local Oxlint with Biome 2.5.11
   everywhere. `biome.base.json` owns shared policy; each TypeScript app has a
   thin local config and `lint` script; root lint delegates to those package
   boundaries rather than scanning across nested configs.
4. **Example quality coverage:** removed stale DTCG scaffold artifacts and
   renamed its package. CI now type-checks and builds all three Storybook
   examples; the modular-scale example is no longer untested.

## Roadmap

### ✅ Complete (condensed)

| Milestone                                                                                                                                      | Done       |
| ---------------------------------------------------------------------------------------------------------------------------------------------- | ---------- |
| Hexagonal restructure + `artx-<layer>-<role>-<subject>` crate naming                                                                           | 2026-06-30 |
| Component domain (JSON in; React/Handlebars out)                                                                                               | 2026-07-31 |
| Storybook UX + specimen instrumentation                                                                                                        | 2026-07-10 |
| Figma → DTCG integration + multi-domain foundation; website cleanup (`docs/` = SoT)                                                            | 2026-08-18 |
| Docs IA migration (45+ pages)                                                                                                                  | 2026-08-11 |
| `DtcgWriter` port + `render-dtcg` + two-stage static ingest + `validate` writability check                                                     | 2026-08-24 |
| Fixture removal (real Figma API only); responsive Figma transform + order plumbing; breakpoint-contract regression fix                         | 2026-08-27 |
| DTCG file-shape parity with `storybook-dtcg` (+ parity test); viewport axis config layer; example consolidation (foundation → storybook-figma) | 2026-08-28 |
| **Axis consumer wiring + schema + example configs + live build + committed materialized artifacts**                                            | 2026-08-31 |
| **In-build breakpoint contract (`breakpoints` domain registry) + deterministic domain order + config comment strip**                           | 2026-08-31 |
| **Scope-first Figma typing (with `resolvedType` fallback) + font-weight materialization**                                                      | 2026-09-01 |
| **Breakpoint-contract documentation sync + responsive DTCG filename migration and stale-file cleanup**                                          | 2026-09-01 |
| **Shared `@raynd/artx-storybook-addons` package consumed by all Storybook examples**                                                            | 2026-09-01 |
| **Shared grid and text-box-fit inspection controls; zero-valued spacing token validation**                                                       | 2026-09-01 |
| **Storybook manifest type resolution; unified package-local Biome linting**                                                                       | 2026-09-01 |

Test baseline (2026-08-31): `cargo test --workspace` green via pre-commit
(cli: 20 lib / 7 build-integration / 9 output-parity).

### 🔄 Active

No active implementation work. Figma `spacing/none = 0px` is now accepted by
the spacing handler; negative values remain invalid.

### Later (intentionally sparse)

- Multi-theme output (one domain per theme) via the public `transform_all_modes` API.
- Additional framework render targets (Web Components, Vue, Svelte).
- Publish/report outbound ports (`TokenPublish`, `TokenReport`).
- CLI backlog: DTCG nested-serialization dedup, `#[allow(dead_code)]` cleanup.
- Typography ergonomics: validate scale names at generation; dynamic scale metadata in Storybook.
- Shared bare overlay primitive architecture (dialog bar, modal, cookie disclaimer, confirm dialog).
- Storybook ergonomics: replace modular-scale's manager DOM-scraping toolbar
  workaround with a supported, version-compatible Storybook API.
- Consider a shared DTCG/Figma Storybook preset/template when the intentionally
  identical example scaffolding becomes costly to maintain.

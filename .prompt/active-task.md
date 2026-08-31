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

### NEXT SESSION (in order)

1. **Materialized file naming rename** (user ask): `<name>.<viewport>.json`
   (e.g. `spacing.vpxs.json` — drop the `vp-N-` index) in `DtcgWriter`
   (`artx-adapter-render-dtcg`) + re-ingest naming + parity test.
   **Open question for the user:** rename the `storybook-dtcg` parity
   reference too, or figma only? (The parity test compares the two sets
   file-by-file — renaming one side alone breaks it.) Also: make the writer
   **clean stale override files** in `tokens_dir` on re-materialize (orphan
   files from an older `mode_map` generation were left on disk; removed
   manually 2026-08-31).
2. **Scope-based typing** in `tokens-figma` transform (user ask): infer token
   type from the Figma **scope**, with `resolvedType` as fallback (today:
   `resolvedType` only).
3. **Docs sync for the contract change**: `architecture/viewport-model.mdx`
   (+ `adapters/figma.mdx`, `cli/configuration.mdx` where they name the
   `settings.breakpoints` pointer) must describe the `breakpoints`-domain-
   registry contract; small `examples/storybook-figma/README.md` wording check.
   (`.prompt/*` sync = done in this checkpoint commit.)
4. **S2 — storybook addons package** (was queued before the round-trip work):
   extract the shared `.storybook/ui` specimens into
   `@raynd/artx-storybook-addons` consumed by all three examples (supersedes
   plan step 6).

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

Test baseline (2026-08-31): `cargo test --workspace` green via pre-commit
(cli: 20 lib / 7 build-integration / 9 output-parity).

### 🔄 Active

1. Materialized file naming rename + writer stale-file cleanup (open
   question: rename the dtcg parity reference too? — see next-session #1).
2. Scope-based typing in `tokens-figma`.
3. S2 storybook addons package.
4. Non-fatal: Figma's `spacing/none = 0px` trips the spacing handler
   ("must be positive") — data-side decision needed (drop the token in Figma,
   or relax the handler for an explicit zero).

### Later (intentionally sparse)

- Multi-theme output (one domain per theme) via the public `transform_all_modes` API.
- Additional framework render targets (Web Components, Vue, Svelte).
- Publish/report outbound ports (`TokenPublish`, `TokenReport`).
- CLI backlog: DTCG nested-serialization dedup, `#[allow(dead_code)]` cleanup.
- Typography ergonomics: validate scale names at generation; dynamic scale metadata in Storybook.
- Shared bare overlay primitive architecture (dialog bar, modal, cookie disclaimer, confirm dialog).

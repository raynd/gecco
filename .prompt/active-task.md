# Active Task & Roadmap

> **Status:** workspace green + committed. `cargo test --workspace` and
> `pnpm lint` pass; `examples/storybook-figma` needs a live `FIGMA_PAT`
> (no offline path), file-based examples build offline. Detailed history
> lives in git log / commit messages, not here — this file tracks current
> state only.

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
| **`.prompt`/`.notes` restructure: AI-facing jump-in vs. human strategy split + `skills.md`**                                                       | 2026-09-01 |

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

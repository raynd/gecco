# Active Task & Roadmap

> **Status:** 2026-08-24 — all work through the CLI `build.rs` split + cross-command
> de-dup + §6.9 command-trait ergonomics is shipped. The next refactor is the
> **Figma → DTCG normalization** plan (see `plans/figma-dtcg-normalization.md`).

## Roadmap

### ✅ Complete

| Milestone                                                                                                   | Done       |
| ----------------------------------------------------------------------------------------------------------- | ---------- |
| Hexagonal restructure (ports + adapters, `artx-<layer>-<role>-<subject>` naming)                            | 2026-06-30 |
| Component domain (`artx-domain-components`, JSON inbound, React + Handlebars renderers, `artx component`)   | 2026-07-31 |
| Verification + docs IA migration (45+ pages, crate naming)                                                  | 2026-08-11 |
| Storybook UX + specimen instrumentation (default light shell, value/spec toggle, grid overlay, trim toggle) | 2026-07-10 |
| Figma → DTCG integration (client, type mapping, alias resolution, per-mode)                                 | 2026-08-18 |
| Multi-domain Figma foundation (agnostic discovery, responsive fan-out)                                      | 2026-08-18 |
| CLI `build.rs` split + cross-command de-dup + §6.9 `run_configured` helper                                  | 2026-08-24 |
| Website cleanup (removed `artx-website`; `docs/` is single source of truth)                                 | 2026-08-18 |

Test baseline: `cargo test --workspace` green (77 domain-tokens, 45 figma, 15
tokens-file, 14 manifest, 8 output_parity, 4 build_integration, 20 cli, plus
adapter unit tests). `pnpm lint` clean.

### 🔄 Active

**Figma → DTCG normalization & unified breakpoint resolution.**
Full plan: [`plans/figma-dtcg-normalization.md`](plans/figma-dtcg-normalization.md).

Summary: make the Figma adapter a true drop-in for the file adapter by
normalizing Figma variables into **on-disk DTCG schema files** via a new
outbound `artx-adapter-render-dtcg` (`DtcgWriter` port), then re-running the
existing DTCG resolver pipeline. One breakpoint-resolution mechanism
(`resolver::resolve_responsive`) serves both `file` and `figma` sources.
Storybook specimen UI (custom addons) becomes the default; Figma examples get a
committed `build/` from a recorded fixture.

### Later (intentionally sparse)

- Deferred CLI backlog (optional, out of scope for the active plan): DTCG
  nested-serialization dedup, dead-code cleanup behind `#[allow(dead_code)]`,
  `build_domain` cosmetic shadowing.
- Typography ergonomics: validate scale names at generation time, dynamic
  Storybook scale-metadata rendering.
- Shared bare overlay primitive architecture (dialog bar, modal, cookie
  disclaimer, confirm dialog) + Storybook coverage.
- Additional framework code targets (Web Components, Vue, Svelte) as
  `artx-adapter-render-*`; publish/report outbound ports (`TokenPublish`,
  `TokenReport`).

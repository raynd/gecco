# Implementation Tracker

## Documentation architecture rollout

| Item | Status | Notes |
|---|---|---|
| `.prompt` high-level index | ✅ Done | `.prompt/knowledge/README.md` |
| Scoped architecture docs | ✅ Done | `architecture/01..06` |
| Plans grouped under `plans/` | ✅ Done | `plan-documentation.md` moved |
| Stale storybook plan removed | ✅ Done | replaced by architecture docs |
| Cross-link cleanup after moves | ✅ Done | references updated |
| AI quick onboarding file | ✅ Done | `.prompt/onboarding.md` |
| Redundancy ownership rules | ✅ Done | added to `.prompt/knowledge/README.md` |
| Docs app theme consistency fix | ✅ Done | light/dark token override cleanup + dark header fix |
| Platform chapter scaffold in docs app | ✅ Done | `platform/vision`, `artx-cli`, `artx-config`, `packages` |
| Viewport hardcoding reduction (CLI + stories + schema) | ✅ Done | ordering from config/breakpoints + dynamic story viewport handling |
| `artx.config.yaml` schema parity | ✅ Done | `schemas/config.schema.json` aligned with current config surface and output formats |
| Config-level viewport alias/output naming mapping | ✅ Done | runtime model + render context + CSS/SCSS/JS/JSON/Manifest outputs |
| Docs taxonomy + page blueprint model | ✅ Done | `documentation/taxonomy`, `documentation/page-blueprints`, sidebar regrouped |
| Blueprint headers on docs pages | ✅ Done | all docs pages include `Status`, `Last verified`, `Owner` |
| Viewport model documentation | ✅ Done | `architecture/viewport-model` + config/manifest/hexagonal/breakpoints updates |
| Roadmap + session log | ✅ Done | `.prompt/knowledge/plans/roadmap.md`, `.prompt/knowledge/plans/session-log.md` |
| Current-state docs shortening | ✅ Done | evolving pages reduced to brief summaries and links |

## Storybook UX + specimen instrumentation rollout (2026-07-10)

| Item | Status | Notes |
|---|---|---|
| Remove Storybook manager/chrome custom UI styling | ✅ Done | default Storybook light shell restored |
| Resolve Storybook package version mismatch warnings | ✅ Done | Storybook packages aligned to `8.6.18` |
| Typography specimen layout refinements | ✅ Done | cleaner metric stacking, line-height placement, compact control labels |
| Vertical rhythm grid toolbar control | ✅ Done | single combined dropdown (`off` + px values) |
| Typography text-box trim toggle | ✅ Done | toolbar toggle added; progressive CSS support via `text-box-trim`/`text-box-edge` |
| Specimen palette alignment to Storybook light UI | ✅ Done | light surfaces + dark text, removed blue-tinted specimen chrome |

## Docs IA + platform narrative refresh (2026-07-13)

| Item | Status | Notes |
|---|---|---|
| Sidebar IA refactor to `About Artx` + dedicated `Getting Started` chapter | ✅ Done | onboarding flow now separated from deep technical references |
| Add roadmap page under platform chapter | ✅ Done | `docs/src/content/docs/platform/roadmap.mdx` |
| Rewrite Vision page with standards-first + framework-agnostic positioning | ✅ Done | clarifies Artx is not a JS framework |
| Rewrite Roadmap page with baseline / next / end-goal split | ✅ Done | explicitly anchors harness platform as end goal |
| Rewrite Documentation Taxonomy to reflect new chapter model | ✅ Done | aligns with updated sidebar structure and audience flow |
| Landing page reset to clean full-screen baseline | ✅ Done | removed interim visual experiments, kept minimal entry surface |

## Hexagonal restructure + component domain (Phases 0–7, 2026-07-31)

| Item | Status | Notes |
|---|---|---|
| Phase 0–5: hexagonal refactor complete | ✅ Done | Full ports-and-adapters layout, CLI composition root |
| Phase 6: component domain | ✅ Done | `artx-domain-components`, JSON inbound, React + HBS outbound |
| Phase 7: verification + docs | ✅ Done | All workspace tests green; stale refs fixed |

## Phase 8: Figma → DTCG Integration (Starting 2026-08-11)

| Item | Status | Owner | Notes |
|---|---|---|---|
| Figma API client scaffolding | ✅ Done | Core | `artx-adapter-tokens-figma` crate created, deps ready |
| Figma variable schema analysis | 🔄 In Progress | Core | Map Figma types → DTCG types |
| Figma API authentication layer | 🔄 Planned | Core | OAuth or token-based access |
| Figma → DTCG transformation logic | 🔄 Planned | Core | Collection/group/variable → DTCG token model |
| Alias resolution for Figma refs | 🔄 Planned | Core | Handle Figma variable aliases → DTCG $value |
| Error handling + validation | 🔄 Planned | Core | Network, auth, schema mismatch errors |
| DTCG output generation | 🔄 Planned | Core | Write `tokens.json` from fetched data |
| CLI command `artx fetch --source figma` | 🔄 Planned | Core | Integrate into build pipeline |
| Tests + mock Figma responses | 🔄 Planned | Core | Unit + integration tests |
| Documentation | 🔄 Planned | Docs | Figma setup, API reference, examples |



| Task | Status | Owner |
|---|---|---|
| Enforce invalid typography scale names as hard CLI errors | 🔄 Ongoing | Core maintainers |
| Enforce minimum 8-step harmonized typography scale in generation config | 🔄 Ongoing | Core maintainers |
| Remove stale Storybook hardcoded scale naming and render active scale metadata dynamically | 🔄 Ongoing | Storybook/docs maintainers |
| Keep `context.md` concise + current | 🔄 Ongoing | Core maintainers |
| Sync docs app pages with architecture docs | 🔄 Ongoing | Docs maintainers |
| Define shared bare overlay primitive architecture (`modal/sidebar/cookie/confirm`) | 🔄 Ongoing | UI architecture maintainers |
| Update tracker on each architecture-impacting change | 🔄 Ongoing | PR author |

## Immediate next slice

1. ✅ Phase 6/7 complete (component domain + docs IA migration)
2. 🔄 Phase 8: Figma → DTCG integration (Figma API client + transformation logic)
3. Maintain typescript quality + architecture enforcement
4. Keep `.prompt/context.md` and `.prompt/knowledge/` in sync with code changes

## Current note

`docs/INTERNAL.md` was replaced with a short current-state pointer doc so the
legacy architecture copy no longer drifts from the actual crate layout.

The manifest already carries modular-scale metadata (`scale_name`, `scale_ratio`,
`scale_base`), and the Storybook renderer remains manifest-driven. No separate
Storybook metadata source is needed for the current baseline.

## Remaining docs IA backlog

✅ **Complete (2026-08-11)** — Migrated all ~24 docs pages from legacy crate naming
  (`artx-core`, `artx-parser`, `artx-generate`, `artx-render-*`) to current hexagonal
  workspace terms (`artx-domain-tokens`, `artx-domain-components`, `artx-adapter-tokens-file`,
  `artx-adapter-tokens-preset`, `artx-adapter-render-*`, etc.).

  Updated files:
  - Architecture: `crates.mdx`, `hexagonal.mdx`, `overview.mdx`
  - Adapters: `parser.mdx`, `scale-generator.mdx`, `renderer.mdx`, `css-renderer.mdx`,
    `scss-renderer.mdx`, `js-renderer.mdx`, `json-renderer.mdx`
  - API: `domain-errors.mdx`, `ports.mdx`, `domain-models.mdx`, `token-naming.mdx`,
    `typography-computation.mdx`
  - Contributing: `conventions.mdx`

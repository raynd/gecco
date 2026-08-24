# Active Task & Roadmap Summary

## product-vision.md

# Artx Initiative

## Epics

- Artx CLI (token engine)
- Artx Component Codegen (component engine)

### Artx CLI — Vision Notes

Artx CLI is the **core product engine**: a Rust-first, hexagonal pipeline that
turns design inputs into stable, production-ready artifacts. It is standards-based
(DTCG) and framework-agnostic.

It covers:

- **Input adapters**: DTCG token files (JSON/YAML), the DTCG 2025.10 resolver
  (file/mode responsive), generator presets (modular typography), and future
  external sources (e.g. Figma/API connectors).
- **Core domain pipeline**: parse → normalize → resolve → validate → render, with
  source-agnostic processing after domain construction.
- **Output adapters**: CSS, SCSS, JS, JSON, Manifest, and Storybook generation.
- **Contract-first delivery**: manifest JSON as the stable downstream contract.
- **Developer workflow**: simple CLI commands for local dev and CI.
- **Extensibility model**: adapter-based architecture so new input/output formats
  are added without changing core business logic.

### Artx Component Codegen — Vision Notes

A second domain that translates **UI component specifications** into working code
for multiple frameworks, reusing the same hexagonal engine and the resolved tokens
from the token domain.

It covers:

- **Component domain** (`artx-domain-components`): a pure AST for components —
  props, states, slots, variants, and token bindings.
- **Inbound**: component spec JSON (and future spec sources) via
  `ComponentSpecSource`.
- **Outbound code adapters**: React/TSX and Handlebars + Zag.js (headless
  interaction) generators, extensible to further frameworks via `ComponentRenderer`.
- **Token integration**: components reference resolved tokens through ports, never
  a direct cross-domain dependency.

## Architecture posture

Two **pure, independent domains** behind **direction-split ports**, with all I/O in
adapters and the CLI as the composition root. Dependency rules are
compiler-enforced (see `.prompt/codebase-summary.md`). In SDLC terms,
Artx owns the full lifecycle from source ingestion to consumable build outputs and
generated component code across product teams and ecosystems.

Architecture reference map:

- `.prompt/context.md` — onboarding + current-state snapshot
- `.prompt/codebase-summary.md` — architecture, crate map, and SDLC
- `.prompt/active-task.md` — roadmap, plans, and implementation tracker

## roadmap.md

# Roadmap

## ✅ Complete (Phases 0–9)

- **Hexagonal restructure (Phases 0–5, 2026-06-30).** ✅ Done
  - Full ports-and-adapters layout (`artx-<layer>-<role>-<subject>` naming)
  - Domains: `artx-domain-tokens`, `artx-domain-components`
  - Ports: `artx-port-inbound`, `artx-port-outbound`
  - Adapters: 14 inbound/outbound crates
  - Byte-stable output (parity-guarded)

- **Component domain (Phase 6, 2026-07-31).** ✅ Done
  - `artx-domain-components` AST implementation
  - JSON inbound adapter (`artx-adapter-components-json`)
  - React TSX renderer (`artx-adapter-render-react`)
  - Handlebars renderer (`artx-adapter-render-hbs`)
  - CLI command: `artx component`

- **Verification + docs (Phase 7, 2026-08-11).** ✅ Done
  - All workspace tests passing (77 domain-tokens, 14 manifest, 3 storybook)
  - Docs IA migration (45+ pages updated to current crate naming)
  - `.prompt/context.md` refactored to hexagonal structure
  - Implementation tracker updated with completion status

- **Figma → DTCG integration (Phase 8, 2026-08-18).** ✅ Done
  - `artx-adapter-tokens-figma` API client with auth + retry/backoff
  - Figma variable types → DTCG type mapping (scope-driven)
  - Token transformation + alias resolution + inlining
  - DTCG output generation with multi-mode support
  - CLI: per-domain `source.type: figma` configuration
  - 31 unit tests + integration tests + parity validation
  - Production-ready adapter docs + example project

- **Website cleanup (2026-08-18).** ✅ Done
  - Deleted redundant `packages/artx-website` (legacy Markdoc site)
  - `/docs` (Astro 6.4.5 + Starlight) is now single source of truth
  - Prompt files consolidated, reduced from ~750 to ~290 LOC

- **Multi-domain Figma foundation (Phase 9, 2026-08-18).** ✅ Done
  - Agnostic collection discovery (name matching + type-based filtering)
  - Config schema: `collection`, `types`, `breakpoints_from`, `responsive_mode`
  - Responsive value extraction (typography/spacing keyed by breakpoint)
  - `examples/storybook-figma-foundation/` parity example + docs
  - 45 figma tests; backward-compatible with Phase 1–6 config

- **CLI `build.rs` split + cross-command de-dup (2026-08-24).** ✅ Done
  - `build/` module: `mod.rs` (orchestrator) + `generation`, `source`, `viewport`
  - Shared `select_domains`, `FigmaSourceConfig::to_source_options`, `MIN_TYPOGRAPHY_STEPS`
  - Generation writes routed through `FileSink`; `build_integration.rs` parity guard
  - See implementation tracker below for the deferred items (§6.4/6.7/6.9/6.10)

## 🔄 Next (Short-term: Phase 10)

- **Phase 10 Planning**
  - Next domain integration or platform expansion
  - Enhanced Figma API capabilities
  - Additional output formats or adapters

- Typography ergonomics refinements
  - Validate scale names at generation time
  - Dynamic Storybook scale metadata rendering
  - (8-step minimum is already enforced via `MIN_TYPOGRAPHY_STEPS`)

- Shared bare overlay primitive architecture
  - dialog bar, modal, cookie disclaimer, confirm dialog
  - Storybook coverage + composition examples

## Later (Long-term, Intentionally Sparse)

- Additional framework code targets (Web Components, Vue, Svelte) as `artx-adapter-render-*`
- Publish/report outbound ports (`TokenPublish`, `TokenReport`)
- Figma Styles API integration (separate from Variables API)
- Harness platform end goal (design-system-in-a-box) — only as validated goals land
- Component generation for additional frameworks/platforms

## implementation-tracker.md

# Implementation Tracker

## CLI refactor — `build.rs` split + cross-command de-dup (2026-08-24)

| Item                                                              | Status      | Notes                                                                                                              |
| ----------------------------------------------------------------- | ----------- | ------------------------------------------------------------------------------------------------------------------ |
| `build.rs` split into `build/{mod,generation,source,viewport}.rs` | ✅ Done     | `mod.rs` is a thin stage orchestrator (~203 LOC); each sub-module ≤ ~200 LOC                                       |
| `source::ingest` (file/resolver + Figma)                          | ✅ Done     | Phase 3 of the plan; shared ingest entry point                                                                     |
| `viewport` sub-module + unit tests                                | ✅ Done     | `resolve_viewport_order`/`parse_length_value`/aliases tested                                                       |
| `select_domains` shared helper (§6.1)                             | ✅ Done     | build/validate/clean use one domain-selection path                                                                 |
| `FigmaSourceConfig::to_source_options()` (§6.2)                   | ✅ Done     | build + validate build identical Figma options from one place                                                      |
| `MIN_TYPOGRAPHY_STEPS` + `validate_generate_config` shared (§6.3) | ✅ Done     | `validate` reuses `generation`'s guards                                                                            |
| Generation writes routed through `FileSink` (§6.5)                | ✅ Done     | `run_generation` takes `&dyn FileSink`; no `std::fs` in build                                                      |
| Drop unused `container` from `generate`/`clean` (§6.8)            | ✅ Done     | `init` kept (uses container for scaffolding)                                                                       |
| `build_integration.rs` byte-stability guard                       | ✅ Done     | 4 tests, self-contained fixtures (no `examples/minimal` dependency)                                                |
| `output_parity.rs` repointed to `storybook-dtcg`                  | ✅ Done     | was broken by `ac3ba68` (deleted `examples/minimal`); now green                                                    |
| §6.9 `main.rs` command-trait ergonomics                           | ✅ Done     | `run_configured<F>()` helper collapses `config::load()` for build/validate/clean; `build_domain` breakpoint rebind |
| §6.4 DTCG dedup, §6.7 dead code, §6.10 shadowing                  | ⏭️ Deferred | Noted in plan §10 (out of scope / lower priority)                                                                  |

**Guardrail held:** no I/O added to domains, no adapter→adapter edges; all hexagonal
boundaries intact. `cargo test --workspace` green (100+ tests, incl. 45 figma).

## Documentation architecture rollout

| Item                                                   | Status  | Notes                                                                               |
| ------------------------------------------------------ | ------- | ----------------------------------------------------------------------------------- |
| `.prompt` high-level index                             | ✅ Done | `.prompt/context.md` (context, summary, active-task)                                |
| Scoped architecture docs                               | ✅ Done | `.prompt/codebase-summary.md` (01–06 consolidated)                                  |
| Plans grouped under `plans/`                           | ✅ Done | `plan-documentation.md` moved                                                       |
| Stale storybook plan removed                           | ✅ Done | replaced by architecture docs                                                       |
| Cross-link cleanup after moves                         | ✅ Done | references updated                                                                  |
| AI quick onboarding file                               | ✅ Done | `.prompt/context.md`                                                                |
| Redundancy ownership rules                             | ✅ Done | added to `.prompt/context.md`                                                       |
| Docs app theme consistency fix                         | ✅ Done | light/dark token override cleanup + dark header fix                                 |
| Platform chapter scaffold in docs app                  | ✅ Done | `platform/vision`, `artx-cli`, `artx-config`, `packages`                            |
| Viewport hardcoding reduction (CLI + stories + schema) | ✅ Done | ordering from config/breakpoints + dynamic story viewport handling                  |
| `artx.config.yaml` schema parity                       | ✅ Done | `schemas/config.schema.json` aligned with current config surface and output formats |
| Config-level viewport alias/output naming mapping      | ✅ Done | runtime model + render context + CSS/SCSS/JS/JSON/Manifest outputs                  |
| Docs taxonomy + page blueprint model                   | ✅ Done | `documentation/taxonomy`, `documentation/page-blueprints`, sidebar regrouped        |
| Blueprint headers on docs pages                        | ✅ Done | all docs pages include `Status`, `Last verified`, `Owner`                           |
| Viewport model documentation                           | ✅ Done | `architecture/viewport-model` + config/manifest/hexagonal/breakpoints updates       |
| Roadmap + session log                                  | ✅ Done | `.prompt/active-task.md` (roadmap + tracker)                                        |
| Current-state docs shortening                          | ✅ Done | evolving pages reduced to brief summaries and links                                 |

## Storybook UX + specimen instrumentation rollout (2026-07-10)

| Item                                                | Status  | Notes                                                                             |
| --------------------------------------------------- | ------- | --------------------------------------------------------------------------------- |
| Remove Storybook manager/chrome custom UI styling   | ✅ Done | default Storybook light shell restored                                            |
| Resolve Storybook package version mismatch warnings | ✅ Done | Storybook packages aligned to `8.6.18`                                            |
| Typography specimen layout refinements              | ✅ Done | cleaner metric stacking, line-height placement, compact control labels            |
| Vertical rhythm grid toolbar control                | ✅ Done | single combined dropdown (`off` + px values)                                      |
| Typography text-box trim toggle                     | ✅ Done | toolbar toggle added; progressive CSS support via `text-box-trim`/`text-box-edge` |
| Specimen palette alignment to Storybook light UI    | ✅ Done | light surfaces + dark text, removed blue-tinted specimen chrome                   |

## Docs IA + platform narrative refresh (2026-07-13)

| Item                                                                      | Status  | Notes                                                          |
| ------------------------------------------------------------------------- | ------- | -------------------------------------------------------------- |
| Sidebar IA refactor to `About Artx` + dedicated `Getting Started` chapter | ✅ Done | onboarding flow now separated from deep technical references   |
| Add roadmap page under platform chapter                                   | ✅ Done | `docs/src/content/docs/platform/roadmap.mdx`                   |
| Rewrite Vision page with standards-first + framework-agnostic positioning | ✅ Done | clarifies Artx is not a JS framework                           |
| Rewrite Roadmap page with baseline / next / end-goal split                | ✅ Done | explicitly anchors harness platform as end goal                |
| Rewrite Documentation Taxonomy to reflect new chapter model               | ✅ Done | aligns with updated sidebar structure and audience flow        |
| Landing page reset to clean full-screen baseline                          | ✅ Done | removed interim visual experiments, kept minimal entry surface |

## Hexagonal restructure + component domain (Phases 0–7, 2026-07-31)

| Item                                   | Status  | Notes                                                        |
| -------------------------------------- | ------- | ------------------------------------------------------------ |
| Phase 0–5: hexagonal refactor complete | ✅ Done | Full ports-and-adapters layout, CLI composition root         |
| Phase 6: component domain              | ✅ Done | `artx-domain-components`, JSON inbound, React + HBS outbound |
| Phase 7: verification + docs           | ✅ Done | All workspace tests green; stale refs fixed                  |

## Phase 8: Figma → DTCG Integration (Complete 2026-08-18)

✅ **All deliverables complete**:

| Item                               | Status  | Notes                                                                |
| ---------------------------------- | ------- | -------------------------------------------------------------------- |
| Figma API client scaffolding       | ✅ Done | `artx-adapter-tokens-figma` crate, HTTP client, retry/backoff        |
| Variable schema analysis + mapping | ✅ Done | Scope-driven type matrix (COLOR, FLOAT+scopes → DTCG types)          |
| Figma API authentication           | ✅ Done | Token-based PAT, env-only storage, redaction in logs                 |
| Figma → DTCG transformation        | ✅ Done | Collection discovery, variable filtering, normalization              |
| Alias resolution                   | ✅ Done | Graph-based resolver, cycle detection, inlining for filtered targets |
| Error handling + validation        | ✅ Done | Network, auth, schema mismatch errors with actionable messages       |
| DTCG output generation             | ✅ Done | Per-mode TokenRegistry, all 6 output formats work                    |
| CLI integration                    | ✅ Done | Per-domain config, source dispatch, live validation                  |
| Tests + fixtures                   | ✅ Done | 31 unit tests, integration tests, parity validation                  |
| Documentation                      | ✅ Done | Adapter reference, troubleshooting table, example project            |

**Commits**: `bd901c2` (Phase 2 transform) → `6ecfacc` (Phase 6 docs) → `fa7aeb1` (website cleanup)  
**Test coverage**: 31 tests in `artx_adapter_tokens_figma`, all passing  
**Status**: Production-ready, backward-compatible, zero blockers

---

## Phase 9: Multi-Domain Figma Foundation Fetching (Complete 2026-08-18)

✅ **All deliverables complete**:

| Item                                                          | Status  | Notes                                                           |
| ------------------------------------------------------------- | ------- | --------------------------------------------------------------- |
| Phase 9 plan (design system foundation)                       | ✅ Done | `.prompt/active-task.md` created                                |
| Agnostic collection discovery algorithm                       | ✅ Done | Name matching, type-based filtering, fuzzy fallback implemented |
| Config schema extension (collection, types, breakpoints_from) | ✅ Done | Phase 9.1 complete                                              |
| Discovery + filtering implementation                          | ✅ Done | Phase 9.2 complete                                              |
| Responsive value extraction (breakpoint linkage)              | ✅ Done | Phase 9.3 complete                                              |
| Multi-domain foundation example                               | ✅ Done | Phase 9.4 complete                                              |
| Docs extension (responsive model, troubleshooting)            | ✅ Done | Phase 9.5 complete                                              |
| Comprehensive fixture-based tests                             | ✅ Done | Phase 9.6 complete                                              |

**Commits**: `bd276af` (Phase 9.1-9.2) → `17268a4` (Phase 9.3) → `5804b10` (Phase 9.4) → `e7fad9e` (Phase 9.5 docs)  
**Test coverage**: Extended test suite with fixture-based tests  
**Status**: Production-ready, multi-domain Figma fetching operational

## Current status

All phases through 9 are complete; the CLI `build.rs` split + cross-command de-dup is
done (2026-08-24), and §6.9 `main.rs` command-trait ergonomics is done. `cargo test
--workspace` is green (100+ tests, incl. 45 figma).

- `docs/INTERNAL.md` was replaced with a short current-state pointer doc so the
  legacy architecture copy no longer drifts from the actual crate layout.
- The manifest carries modular-scale metadata (`scale_name`, `scale_ratio`,
  `scale_base`); the Storybook renderer is manifest-driven — no separate
  Storybook metadata source is needed.
- Docs IA migration is complete: all ~24 pages use current hexagonal crate naming
  (`artx-domain-tokens`, `artx-domain-components`, `artx-adapter-tokens-file`,
  `artx-adapter-tokens-preset`, `artx-adapter-render-*`, etc.).

**Figma integration (Phases 1–9)** is production-ready. Architecture guarantee
(non-negotiable boundaries):

```text
Figma REST API → Inbound Adapter → TokenSource Port → Domain Pipeline → Outbound Adapters
```

1. Figma-specific logic stays in the `tokens-figma` adapter only
2. Domain crates have zero Figma dependencies
3. Outbound adapters remain source-agnostic
4. Quality equivalent to file-based sources

**Agnostic design principle** (guides the adapter): it does not assume collection
names, variable structure, or breakpoint organization — users configure these
explicitly; discovery is algorithmic (name matching, type-based filtering), so the
same adapter code serves different Figma design systems.

**Open backlog** (intentionally sparse — see Roadmap above):

- Typography ergonomics: validate scale names at generation time, dynamic
  Storybook scale-metadata rendering. (8-step minimum is already enforced
  via `MIN_TYPOGRAPHY_STEPS`.)
- Shared bare overlay primitive architecture (dialog bar, modal, cookie disclaimer,
  confirm dialog) + Storybook coverage.
- Deferred CLI items (from the completed refactor plan): DTCG nested-serialization
  dedup (`generate.rs` vs `build`), dead-code cleanup behind `#[allow(dead_code)]`,
  `build_domain` cosmetic shadowing.
- §6.9 `main.rs` command-trait ergonomics is done: `run_configured<F>()` loads the
  config once for the `build`/`validate`/`clean` arms.
- Keep `.prompt/context.md`, `codebase-summary.md`, and `active-task.md` in sync
  with code changes.

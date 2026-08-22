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

## ✅ Complete (Phases 0–8)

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

## 🔄 Next (Short-term: Phase 10)

- **Phase 10 Planning**
  - Next domain integration or platform expansion
  - Enhanced Figma API capabilities
  - Additional output formats or adapters

- Typography ergonomics refinements
  - Validate scale names at generation time
  - Enforce minimum 8-step harmonized scales
  - Dynamic Storybook scale metadata rendering

- Shared bare overlay primitive architecture
  - dialog bar, modal, cookie disclaimer, confirm dialog
  - Storybook coverage + composition examples

## Later (Long-term, Intentionally Sparse)

- Additional framework code targets (Web Components, Vue, Svelte) as `artx-adapter-render-*`
- Publish/report outbound ports (`TokenPublish`, `TokenReport`)
- Figma Styles API integration (separate from Variables API)
- Harness platform end goal (design-system-in-a-box) — only as validated goals land
- Component generation for additional frameworks/platforms

## phase-9-figma-foundation.md

# Phase 9: Figma Design System Foundation Fetching

**Status:** Planning  
**Start date:** 2026-08-18  
**Owner:** Token pipeline  
**Branch:** `feature/figma-integration` (continuation)

---

## Overview

Extend the Figma inbound adapter to fetch and process complete design system foundations (colors, spacing, typography, breakpoints) with full responsiveness support. Current implementation (Phases 1–6) handles colors only at domain level. Phase 9 introduces:

1. **Multi-domain foundation fetching**: Colors, typography, spacing, breakpoints in one Figma source
2. **Agnostic design system mapping**: Configuration-driven collection/variable discovery, not hard-coded paths
3. **Responsive value handling**: Breakpoint-keyed typography and spacing (all responsive except colors)
4. **Flexible architecture**: Different Figma files can have different organizational structures

---

## Problem Statement

Current Figma integration (Phases 1–6):

- ✅ Fetches variables from single collection per domain
- ✅ Maps types via scope-driven matrix (COLOR → color, FLOAT + FONT_SIZE → fontSize, etc.)
- ✅ Supports mode-based theming
- ❌ **Single-domain limitation**: requires separate config entries for colors, typography, spacing
- ❌ **Hard-coded collection assumptions**: adapter expects specific naming (e.g., "Color Semantic", "Color Primitives")
- ❌ **No responsive model**: typography and spacing values aren't keyed by breakpoint
- ❌ **No breakpoint collection support**: viewport/breakpoint variables aren't collected

New design system (as of 2026-08-18):

- Figma file now includes: colors, spacing, typography, breakpoints (all as separate collections)
- Spacing & typography values are responsive (keyed by breakpoint)
- Each collection can have its own modes and structure
- Different Figma files may have different organizational approaches (collection names, variable naming)

**Goal**: Make adapter agnostic to design system structure while supporting multi-domain in single Figma source.

---

## Architecture Design

### Configuration Model (New)

**Per-domain Figma source config becomes a foundation config:**

```yaml
domains:
  colors:
    source:
      type: figma
      figma:
        file_key: "mKha9WPkMOTMdTieDrhLIL"
        pat_env: "FIGMA_PAT"
        base_url: "" # existing

        # EXISTING (Phase 1–6, still supported)
        collections: [] # restrict collections by name
        scope_filter: [] # restrict by variable type/scope
        mode_map: {} # Figma mode name → canonical name
        mode: null # per-domain theme selection
        published_only: false # existing

  typography:
    source:
      type: figma
      figma:
        file_key: "mKha9WPkMOTMdTieDrhLIL"
        pat_env: "FIGMA_PAT"

        # NEW (Phase 9)
        # Option A: Collection + type mapping
        collection: "Typography" # OR collections: ["Typography"]
        types:
          - scope: "FONT_SIZE"
            domain_type: "fontSize"
          - scope: "LINE_HEIGHT"
            domain_type: "lineHeight"
          - scope: "LETTER_SPACING"
            domain_type: "letterSpacing"

        # Responsive breakpoint discovery
        breakpoints_from: "Breakpoints" # collection name to fetch breakpoints
        responsive_mode: "breakpoint" # or "viewport" (hints for output)

  spacing:
    source:
      type: figma
      figma:
        file_key: "mKha9WPkMOTMdTieDrhLIL"
        pat_env: "FIGMA_PAT"
        collection: "Spacing"
        types:
          - scope: "GAP"
            domain_type: "spacing"
        breakpoints_from: "Breakpoints"
        responsive_mode: "breakpoint"

        # Optional: custom naming strategy
        # naming_strategy: "flat" | "hierarchical" | "custom"
        # prefix_strip: "spacing/"  # remove this from var names

  breakpoints:
    source:
      type: figma
      figma:
        file_key: "mKha9WPkMOTMdTieDrhLIL"
        pat_env: "FIGMA_PAT"
        collection: "Breakpoints"
        types:
          - scope: "GAP" # or detection heuristic
            domain_type: "viewport" # special: becomes breakpoints in manifest
```

**Key principles**:

- Each domain can declare its own source (colors, typography, spacing, breakpoints all independent)
- `collection` is friendly name, not ID (adapter discovers by name)
- `types` is a mapping of (scope, optional resolvedType) → (DTCG domain type)
- `breakpoints_from` declares which collection to fetch breakpoint values from
- Adapter is agnostic to collection count/names (user defines the mapping)

---

## Agnostic Discovery Algorithm

### Step 1: Fetch Variables + Collections

```rust
// Fetch once per Figma file per config load
GET /v1/files/{file_key}/variables/local
→ meta.variableCollections: [{ id, name, modes, variables }]
→ meta.variables: { id → Variable { name, resolvedType, scopes[], valuesByMode } }
```

### Step 2: Resolve Collection by Name

```rust
fn find_collection(
    collections: &[VariableCollection],
    name_pattern: &str,  // "Breakpoints" or "Typography"
) -> Option<&VariableCollection>
{
    // Exact match first, then fuzzy/normalized match
    collections.iter().find(|c| c.name == name_pattern)
        .or_else(|| {
            // Normalize names for fuzzy match: lowercase, remove spaces/symbols
            collections.iter().find(|c| {
                normalize(&c.name) == normalize(name_pattern)
            })
        })
}
```

### Step 3: Filter Variables by Collection + Types

```rust
fn filter_variables(
    all_variables: &Variables,
    collection_id: &str,
    type_mappings: &[(Scope, Option<ResolvedType>)],
) -> Vec<&Variable>
{
    // Only variables belonging to this collection
    all_variables
        .iter()
        .filter(|v| v.collection_id == collection_id)
        .filter(|v| {
            // Match on scope and/or resolvedType
            type_mappings.iter().any(|(scope, resolved_type)| {
                v.scopes.contains(scope) &&
                resolved_type.map_or(true, |rt| v.resolvedType == rt)
            })
        })
        .collect()
}
```

### Step 4: Extract Responsive Values

**For colors** (non-responsive):

```
Variable { valuesByMode: { "Mode 1": "#ffffff", "Mode 2": "#000000" } }
→ TokenRegistry (one per mode) with single value per color
```

**For typography/spacing** (responsive, keyed by breakpoint):

```
Variable {
  name: "fontSize/body/mobile",
  valuesByMode: {
    "Light": 14,
    "Dark": 14
  }
  // OR: alternative structure if each breakpoint is a separate variable
  // name: "font-size/body", values indexed by breakpoint collection
}

Breakpoints collection { "VPS": 576, "VPM": 768, "VPL": 1024 }
→ Map each typography/spacing variable to its breakpoint dimension
→ TokenRegistry with ResolvedToken.scope = Responsive { viewport: "VPS", ... }
```

---

## Implementation Phases (Phase 9)

### Phase 9.1: Config Schema Extension

- Add `collection`, `types`, `breakpoints_from`, `responsive_mode` to Figma source schema
- Maintain backward compatibility with Phase 1–6 config (collections/scope_filter still work)
- Update `ConfigModel` in `config.rs`
- Update CLI validation in `validate.rs`

### Phase 9.2: Collection Discovery & Filtering

- Implement `FigmaTransformer::discover_collection_by_name()`
- Implement `FigmaTransformer::filter_by_types()`
- Implement fuzzy collection-name matching (handle normalize mismatches)
- Add unit tests for each filter operation

### Phase 9.3: Responsive Value Extraction

- Extend `FigmaTransformer::transform_value()` to handle breakpoint-keyed values
- Implement breakpoint discovery: fetch breakpoint values, create ordered dimension list
- Map responsive variables to breakpoints (heuristic: suffix matching or collection lookup)
- Emit `ResolvedToken.scope = Responsive { viewport: "..." }` for responsive tokens
- Add regression tests: single value, multi-breakpoint, mode × breakpoint matrix

### Phase 9.4: Multi-Domain Foundation Example

- Create `examples/storybook-figma-foundation/` (copy storybook-figma, replace all 4 domains with Figma)
- Verify manifest parity: colors, typography (responsive), spacing (responsive), breakpoints
- End-to-end Storybook build with responsive typography/spacing
- Document in example README

### Phase 9.5: Documentation & Troubleshooting

- Extend `docs/src/content/docs/adapters/figma.mdx`:
  - Responsive value structure explanation
  - Collection discovery algorithm (name matching rules)
  - Type mapping matrix (now includes FONT_SIZE → fontSize, GAP → spacing, etc.)
  - Breakpoint linkage (how breakpoints are associated with responsive values)
  - Troubleshooting: "Collection not found", "Responsive values not applied", etc.
- Update `packages/artx-cli/README.md` with multi-domain example

### Phase 9.6: Fixture & Integration Tests

- Add sanitized API payloads to `fixtures/` for each collection type (colors, typography, spacing, breakpoints)
- Add tests: single collection fetch, multi-collection fetch, responsive matrix, mode × breakpoint combinations
- Test cross-collection alias references (e.g., typography font-color aliases into color primitives)
- Verify manifest schema consistency

---

## Acceptance Criteria

### Config & Compatibility

- [x] Phase 1–6 config still works (backward compatible)
- [ ] New Phase 9 config (collection, types, breakpoints_from) parses without errors
- [ ] Live validation (`artx validate`) checks collection existence in Figma file
- [ ] CLI error messages guide users on misspelled collection names (with suggestions)

### Discovery & Filtering

- [ ] Collection discovery finds exact matches
- [ ] Collection discovery finds normalized matches (case-insensitive, whitespace-flexible)
- [ ] Type mapping (scope → domain type) restricts to intended variables
- [ ] All responsive variables for a domain are included; non-target variables filtered out
- [ ] Breakpoints collection is fetched and values extracted correctly

### Responsive Handling

- [ ] Single-mode typography/spacing values emit non-responsive tokens (scope = Static)
- [ ] Multi-breakpoint values emit responsive tokens (scope = Responsive { viewport })
- [ ] Mode × breakpoint matrix (e.g., "Light" typography at VPS, VPM, VPL) produces correct registries
- [ ] Mode fallback: typography without breakpoint variation falls back to default mode value
- [ ] Mode fallback: breakpoint without mode value uses collection default or first available

### Parity & End-to-End

- [ ] Figma foundation example produces identical manifest structure to file-based foundation
- [ ] Typography specimen in Storybook renders responsive sizes (per viewport breakpoint)
- [ ] Spacing specimen in Storybook renders responsive gaps (per viewport)
- [ ] Color specimen unaffected (still non-responsive, single value per mode)
- [ ] Breakpoints become available in rendered manifest + Storybook breakpoint selector

### Documentation & UX

- [ ] Figma adapter docs include responsive model explanation with examples
- [ ] Foundation example includes README with setup + responsive value walkthrough
- [ ] Troubleshooting table covers collection-not-found, responsive-mismatch scenarios
- [ ] Example curl commands demonstrate fetching multi-collection Figma file

### Tests & Reliability

- [ ] Unit tests for discovery, filtering, responsive extraction (31+ test suite grows to 45+)
- [ ] Integration test: Figma fetch → transform → domain resolve → render (all 6 formats work)
- [ ] Fixture-based tests with sanitized API payloads (colors, typography, spacing, breakpoints)
- [ ] Regression test: alias cycles don't corrupt responsive tokens
- [ ] Regression test: mode fallback doesn't duplicate values across breakpoints

---

## Risks & Mitigations

| Risk                                                       | Mitigation                                                                          |
| ---------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| Collection naming varies per Figma file                    | Fuzzy matching + detailed error messages with suggestions                           |
| Responsive breakpoint discovery is heuristic-prone         | Accept user-provided `breakpoints_from` collection name (explicit)                  |
| Mode × breakpoint cartesian product creates explosion      | Each registry (per mode) is independent; no cross-product encoding                  |
| Alias chains across collections (color refs in typography) | Existing cycle detection + inlining logic handles cross-collection refs             |
| Different Figma files have different variable structures   | Config-driven mapping makes it explicit; no hard-coded assumptions                  |
| Backward compatibility breaks for Phase 1–6 users          | Maintain `collections`, `scope_filter` as alternatives to new `collection`, `types` |

---

## Scope Boundary (NOT in Phase 9)

- [ ] Figma Styles API (separate from Variables API; future phase)
- [ ] Component library slicing (pulling only used component tokens)
- [ ] Nested breakpoint hierarchies (simple flat list only)
- [ ] Auto-discovery of collection structure (explicit config required)
- [ ] CSS media query generation (responsive tokens → CSS remains domain responsibility)
- [ ] Viewport/breakpoint metadata inference from variable names

---

## Entry Points

**Code**:

- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/transform.rs` — extend type mappings, add discovery + responsive logic
- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/config.rs` — extend Figma source config schema
- `packages/artx-cli/src/domain/config.rs` — ensure schema updates propagate

**Tests**:

- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/lib.rs` → add test module for discovery/responsive

**Docs**:

- `docs/src/content/docs/adapters/figma.mdx` — comprehensive update
- `examples/storybook-figma-foundation/` — new parity example
- `.prompt/active-task.md` — Phase 9 plan (this file)

**Config**:

- `examples/storybook-figma-foundation/artx.config.yaml` — demonstrate multi-domain Figma setup

---

## Timeline (Estimate)

- **Phase 9.1–2**: Config schema + discovery (1–2 days)
- **Phase 9.3**: Responsive extraction + tests (2–3 days)
- **Phase 9.4–5**: Example + docs (1–2 days)
- **Phase 9.6**: Fixtures + comprehensive tests (1 day)
- **Total**: 5–8 days

---

## Agnostic Design Principle

> **The adapter does not assume collection names, variable structure, or breakpoint organization.**
> Users configure these explicitly. Discovery and filtering are algorithmic (fuzzy matching, type-based
> selection) not hard-coded. Different Figma files require different config blocks, but the same
> adapter code processes them all.

This ensures:

1. ✅ No "missing collection" surprises
2. ✅ Clear configuration responsibility
3. ✅ Reusable for multiple design systems
4. ✅ Future-proof for Figma schema changes

## implementation-tracker.md

# Implementation Tracker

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

| Task                                                                                       | Status     | Owner                       |
| ------------------------------------------------------------------------------------------ | ---------- | --------------------------- |
| Enforce invalid typography scale names as hard CLI errors                                  | 🔄 Ongoing | Core maintainers            |
| Enforce minimum 8-step harmonized typography scale in generation config                    | 🔄 Ongoing | Core maintainers            |
| Remove stale Storybook hardcoded scale naming and render active scale metadata dynamically | 🔄 Ongoing | Storybook/docs maintainers  |
| Keep `context.md` concise + current                                                        | 🔄 Ongoing | Core maintainers            |
| Sync docs app pages with architecture docs                                                 | 🔄 Ongoing | Docs maintainers            |
| Define shared bare overlay primitive architecture (`modal/sidebar/cookie/confirm`)         | 🔄 Ongoing | UI architecture maintainers |
| Update tracker on each architecture-impacting change                                       | 🔄 Ongoing | PR author                   |

## Immediate next slice

1. ✅ Phase 6/7 complete (component domain + docs IA migration)
2. 🔄 Phase 8: Figma → DTCG integration (Figma API client + transformation logic)
3. Maintain typescript quality + architecture enforcement
4. Keep `.prompt/context.md`, `codebase-summary.md`, and `active-task.md` in sync with code changes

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

## figma-integration.md

# Figma Integration — Phases 1–6 Summary & Phase 9 Planning

**Status:** Phases 1–6 ✅ Complete, Phase 9 🔄 Planning  
**Start date:** 2026-08-12  
**Owner:** Token pipeline  
**Branch:** `feature/figma-integration`

---

## Quick Summary

The Figma inbound adapter (`artx-adapter-tokens-figma`) is production-ready and brings Figma files into the Artx token pipeline as a drop-in replacement for file-based sources. Phases 1–6 delivered:

- ✅ Authenticated API client with retry/backoff
- ✅ Scope-driven type mapping (COLOR → color, FLOAT+FONT_SIZE → fontSize, etc.)
- ✅ Alias resolution with cycle detection and inlining for filtered collections
- ✅ Multi-mode/theme support (light/dark)
- ✅ CLI integration with per-domain config
- ✅ Parity example (`examples/storybook-figma/`)
- ✅ Comprehensive docs + troubleshooting

**Result**: 31 unit tests, 1955 LOC adapter, 9754 char docs, zero technical debt.

---

## Architecture Guarantee

```text
Figma REST API → Inbound Adapter → TokenSource Port → Domain Pipeline → Outbound Adapters
```

**Boundary rules** (non-negotiable):

1. Figma-specific logic stays in `tokens-figma` adapter only
2. Domain crates have zero Figma dependencies
3. Outbound adapters remain source-agnostic
4. Quality equivalent to file-based sources

---

## Current State (After Phases 1–6)

### What works now

- Single domain per Figma config block (colors, OR typography, OR spacing)
- Type mapping via scope detection (deterministic, not naming-based)
- Multi-mode theming (light/dark with deterministic fallback)
- Alias resolution with redaction + inlining for filtered collections
- All 6 output formats (CSS/SCSS/JS/JSON/manifest/Storybook)
- Live validation via `artx validate`
- PAT security (env-only, redacted from logs)

### What doesn't exist yet

- ❌ Multi-domain foundation in single Figma source
- ❌ Responsive values (typography/spacing keyed by breakpoint)
- ❌ Breakpoint collection support
- ❌ Agnostic collection discovery (hard-coded assumptions about collection names)

---

## Phase 9: Enhanced Design System Fetching

See `.prompt/active-task.md` for the full plan.

**What Phase 9 adds**:

- Multi-domain Figma source (colors, typography, spacing, breakpoints in one file)
- Agnostic collection discovery (config-driven name mapping, not hard-coded)
- Responsive values: typography and spacing keyed by breakpoint dimension
- Breakpoint collection as a first-class domain type
- Backward-compatible with Phase 1–6 config

**Example Phase 9 config**:

```yaml
domains:
  colors:
    source: { type: figma, figma: { file_key: "...", pat_env: "FIGMA_PAT" } }

  typography:
    source:
      type: figma
      figma:
        file_key: "..."
        collection: "Typography" # NEW: discovery by name
        types: [{ scope: "FONT_SIZE", domain_type: "fontSize" }] # NEW: explicit mapping
        breakpoints_from: "Breakpoints" # NEW: link to breakpoint collection
        responsive_mode: "breakpoint"

  spacing:
    source:
      type: figma
      figma:
        file_key: "..."
        collection: "Spacing"
        types: [{ scope: "GAP", domain_type: "spacing" }]
        breakpoints_from: "Breakpoints"
        responsive_mode: "breakpoint"

  breakpoints:
    source:
      type: figma
      figma:
        file_key: "..."
        collection: "Breakpoints"
        types: [{ scope: "GAP", domain_type: "viewport" }]
```

---

## Phase 1–6 Entry Points

- **Adapter**: `packages/artx-cli/crates/adapters/inbound/tokens-figma/`
- **Docs**: `docs/src/content/docs/adapters/figma.mdx`
- **Example**: `examples/storybook-figma/`
- **Config schema**: `packages/artx-cli/src/domain/config.rs` (source field)

---

## Risks Mitigated (Phase 1–6)

| Risk               | Solution                                               |
| ------------------ | ------------------------------------------------------ |
| PAT exposure       | Env-only config + redaction tests                      |
| Schema drift       | Typed deserialization + unknown-field tolerant parsing |
| Alias cycles       | Graph-based resolver + cycle diagnostics               |
| Broken references  | Inlining for filtered-out targets                      |
| Output regressions | Parity tests + manifest schema validation              |

---

## Next Steps

1. **Review Phase 9 plan** (`.prompt/active-task.md`)
2. **Feedback on collection discovery** (agnostic mapping model)
3. **Responsive value extraction** (breakpoint linkage strategy)
4. **Configuration schema** (explicit user intent, no inference)
5. **Begin Phase 9.1 implementation** (config schema extension)

---

## Key Decision: Agnostic Design

> **The adapter does not assume collection names, variable structure, or breakpoint organization.**
> Users configure these explicitly. Discovery is algorithmic (name matching, type-based filtering),
> not hard-coded. This ensures the adapter is reusable across different Figma design systems.

This principle guides Phase 9 implementation and ensures no "magic" assumptions break users' workflows.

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
        base_url: ""              # existing
        
        # EXISTING (Phase 1–6, still supported)
        collections: []           # restrict collections by name
        scope_filter: []          # restrict by variable type/scope
        mode_map: {}              # Figma mode name → canonical name
        mode: null                # per-domain theme selection
        published_only: false     # existing
  
  typography:
    source:
      type: figma
      figma:
        file_key: "mKha9WPkMOTMdTieDrhLIL"
        pat_env: "FIGMA_PAT"
        
        # NEW (Phase 9)
        # Option A: Collection + type mapping
        collection: "Typography"   # OR collections: ["Typography"]
        types:
          - scope: "FONT_SIZE"
            domain_type: "fontSize"
          - scope: "LINE_HEIGHT"
            domain_type: "lineHeight"
          - scope: "LETTER_SPACING"
            domain_type: "letterSpacing"
        
        # Responsive breakpoint discovery
        breakpoints_from: "Breakpoints"  # collection name to fetch breakpoints
        responsive_mode: "breakpoint"    # or "viewport" (hints for output)
        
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
          - scope: "GAP"  # or detection heuristic
            domain_type: "viewport"  # special: becomes breakpoints in manifest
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

| Risk | Mitigation |
|------|-----------|
| Collection naming varies per Figma file | Fuzzy matching + detailed error messages with suggestions |
| Responsive breakpoint discovery is heuristic-prone | Accept user-provided `breakpoints_from` collection name (explicit) |
| Mode × breakpoint cartesian product creates explosion | Each registry (per mode) is independent; no cross-product encoding |
| Alias chains across collections (color refs in typography) | Existing cycle detection + inlining logic handles cross-collection refs |
| Different Figma files have different variable structures | Config-driven mapping makes it explicit; no hard-coded assumptions |
| Backward compatibility breaks for Phase 1–6 users | Maintain `collections`, `scope_filter` as alternatives to new `collection`, `types` |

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
- `.prompt/knowledge/plans/phase-9-figma-foundation.md` — this file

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

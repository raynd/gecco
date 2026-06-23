# Domain-Specific Architecture Refactor Plan

**Date:** 2026-06-23  
**Status:** Planning phase  
**Priority:** HIGH (foundational for future growth)

## Current Architecture Issue

The current pipeline uses a **generic approach** with a bridge layer:

```
DTCG Format (dtcg.rs)
    ↓
Parser (YAML/JSON agnostic)
    ↓
Resolver (generic reference resolution)
    ↓
to_legacy_batch() [BRIDGE]
    ↓
Domain-agnostic TokenBatch (models.rs)
    ↓
Renderers (CSS, SCSS, JS, JSON)
```

**Problem:** All domains (Typography, Colors, Spacing) use the same code path with a **lossy bridge** (`to_legacy_batch`). As project grows with more domains, this becomes:
- Hard to add domain-specific features
- Hard to optimize per-domain rendering
- Hard to add domain-specific validation
- Hard to support complex composite types (Shadow, Border)

## Proposed Architecture

Create **domain-specific modules** with their own implementation:

```
artx-domain-typography/
  ├── src/
  │   ├── lib.rs
  │   ├── models.rs          (Typography-specific token types)
  │   ├── generator.rs       (Scale computation)
  │   ├── naming.rs          (Typography naming rules)
  │   └── renderer.rs        (Typography → {CSS, SCSS, JS, JSON})

artx-domain-colors/
  ├── src/
  │   ├── lib.rs
  │   ├── models.rs          (Color-specific token types)
  │   ├── palette.rs         (Palette management)
  │   ├── theme.rs           (Light/dark theming)
  │   └── renderer.rs        (Color → {CSS, SCSS, JS, JSON})

artx-domain-spacing/
  ├── src/
  │   ├── lib.rs
  │   ├── models.rs          (Spacing-specific token types)
  │   ├── scales.rs          (Spacing scale presets)
  │   └── renderer.rs        (Spacing → {CSS, SCSS, JS, JSON})
```

## Benefits

| Aspect | Current | Proposed |
|--------|---------|----------|
| Feature complexity | Shared | Domain-specific |
| Validation rules | Generic | Per-domain |
| Rendering logic | Generic | Optimized |
| Composite types | Limited | Full support |
| Dark/light theming | Not supported | Colors domain feature |
| Scale generation | Only typography | Optional per-domain |
| Code reusability | High coupling | Loose coupling |
| Testing | Global test suite | Per-domain tests |
| Future domains | Hard to add | Easy to add |

## Architecture Overview

```
┌─────────────────────────────────────────┐
│ CLI Layer (build.rs)                    │
│ - Dispatches to domain handler          │
│ - Coordinates rendering output          │
└────────────────────┬────────────────────┘
                     │
        ┌────────────┼────────────┐
        ↓            ↓            ↓
   ┌─────────┐  ┌─────────┐  ┌─────────┐
   │Typography│  │ Colors  │  │ Spacing │
   │ Handler  │  │Handler  │  │ Handler │
   └────┬────┘  └────┬────┘  └────┬────┘
        │            │            │
        └────────────┼────────────┘
                     ↓
        ┌────────────────────────┐
        │ Shared Infrastructure  │
        ├────────────────────────┤
        │ - DTCG Parser          │
        │ - Reference Resolver   │
        │ - Renderers (CSS/JS)   │
        │ - Naming System        │
        └────────────────────────┘
```

## Implementation Phases

### Phase 1: Create Domain Handler Trait (Foundation)
**Goal:** Define contract for domain-specific handlers

**Files to create:**
- `artx-core/src/domain/handler.rs` — DomainHandler trait
  ```rust
  pub trait DomainHandler {
    type Token;           // Domain-specific token type
    type Config;          // Domain-specific config
    
    fn parse(&self, config: &Self::Config) → Result<Self::Token>;
    fn validate(&self, token: &Self::Token) → Result<()>;
    fn render(&self, tokens: Vec<Self::Token>) → Result<Map<String, String>>;
  }
  ```

**Changes:**
- Add `handler.rs` to domain module
- Keep existing code intact (no breaking changes)

**Duration:** 2-3 hours

### Phase 2: Implement Typography Handler
**Goal:** Extract Typography as first domain handler

**Files to refactor:**
- Create `artx-domain-typography/src/handler.rs`
- Move `TypographyGenerator` logic here
- Implement `DomainHandler` trait
- Add typography-specific validation

**Changes:**
- Keep `artx-generate` for now (shared with other domains)
- Create new crate `artx-domain-typography`
- Update `build.rs` to use new handler

**Duration:** 4-5 hours

### Phase 3: Implement Colors Handler
**Goal:** Restructure Colors as domain handler

**Files to create:**
- Create `artx-domain-colors/src/handler.rs`
- Add palette management
- Add light/dark theme support
- Implement `DomainHandler` trait

**Changes:**
- New crate `artx-domain-colors`
- Add `palette.rs` for color organization
- Add `theme.rs` for light/dark mode
- Update `build.rs` to use new handler

**Duration:** 4-5 hours

### Phase 4: Implement Spacing Handler
**Goal:** Restructure Spacing as domain handler

**Files to create:**
- Create `artx-domain-spacing/src/handler.rs`
- Add spacing scale management
- Implement `DomainHandler` trait

**Changes:**
- New crate `artx-domain-spacing`
- Add `scales.rs` for scale presets
- Update `build.rs` to use new handler

**Duration:** 2-3 hours

### Phase 5: Consolidation & Cleanup
**Goal:** Remove generic pipeline bridge, optimize

**Changes:**
- Remove `to_legacy_batch()` bridge (no longer needed)
- Consolidate shared utilities
- Update tests across new crates
- Performance profiling

**Duration:** 3-4 hours

## Risk Mitigation

| Risk | Mitigation |
|------|-----------|
| Breaking existing code | Implement behind feature gates, keep old code path |
| Test coverage gaps | Add comprehensive tests per domain |
| Performance regression | Benchmark each phase |
| Migration complexity | Incremental rollout (Phase 1-3 parallel OK) |

## Success Criteria

- ✅ Domain handler trait defined and tested
- ✅ Typography, Colors, Spacing each have domain-specific implementation
- ✅ No breaking changes to CLI interface
- ✅ All tests pass
- ✅ Documentation updated
- ✅ Future domains can be added in <2 hours

## Notes

**Why now?**
- Only 3 domains currently (manageable size)
- v0.4.1 stable (low risk of disruption)
- Project will likely need 5-10+ domains (borders, shadows, effects, etc.)
- Better to refactor now than after 10 domains exist

**What stays shared?**
- DTCG parser (all domains use it)
- Renderers (CSS, SCSS, JS, JSON generation)
- Reference resolver (cross-domain links)
- Naming system (common patterns)
- CLI interface (build, generate, validate)

**What becomes domain-specific?**
- Token models (e.g., TypographyValue vs ColorValue)
- Computation logic (scales for typo, palette for colors)
- Validation rules
- Rendering optimization per domain

## Example: Future "Shadow" Domain

With new architecture:

```rust
// Create new crate
artx-domain-shadow/src/handler.rs

impl DomainHandler for ShadowHandler {
  type Token = ShadowToken {
    name: String,
    x: f64, y: f64, blur: f64, spread: f64, color: String,
    inset: bool,
  };
  
  fn validate(&self, token: &ShadowToken) → Result<()> {
    // Shadow-specific validation
    if token.blur < 0.0 { /* error */ }
  }
  
  fn render(&self, tokens: Vec<ShadowToken>) → Result<Map<String, String>> {
    // Render as: box-shadow: 0 4px 6px rgba(...)
  }
}

// Add to config
domains:
  shadows:
    source: ./tokens/shadows.yaml
    subject: shadow
```

Takes 1-2 hours with this architecture. Currently impossible.

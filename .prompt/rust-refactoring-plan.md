# Rust Codebase Refactoring Plan

## Executive Summary

The Rust codebase (11 crates, 45 files) is **functionally complete** but in a **migration phase**. Code quality is good (100% module docs coverage), but architectural cleanup is needed.

**Status:** v0.5.0 domain handler architecture implemented, but legacy bridge (`to_legacy_batch`) still in use.

---

## Key Findings

### ✅ Strengths
- **Consistent structure**: All 45 Rust files have module-level documentation
- **Clean crate separation**: 11 crates with clear boundaries
- **Domain handlers work**: All 3 domains (typography, colors, spacing) functional
- **No compiler warnings**: Clippy clean

### ⚠️ Issues Found

#### 1. Legacy Artifacts (High Priority)
- **target/ contains old artx-source-yaml artifacts**
  - `target/debug/libartx_source_yaml.rlib` still present
  - `target/debug/.fingerprint/artx-source-yaml-*` artifacts
  - **Action**: Clean target/ directory
  
#### 2. Migration Bridge Still Active (High Priority)
- **`to_legacy_batch()` bridge** still used in 3 places:
  - `artx-cli/src/commands/build.rs:125`
  - `artx-cli/src/commands/convert.rs:115, 124`
  - **Issue**: Handlers process tokens, then convert to legacy format for rendering
  - **Impact**: Lossy conversion, can't leverage domain-specific metadata
  
#### 3. Dead Code Markers (Medium Priority)
- **6 files with `#[allow(dead_code)]`:**
  - `artx-cli/src/handlers.rs:12` - `initialize_handlers()` marked dead but actively used!
  - `artx-cli/src/config.rs` - unused config fields
  - `artx-cli/src/output.rs` - unused helper functions
  - All 3 domain handler implementations
  - **Issue**: False positives hiding real dead code
  
#### 4. Placeholder Code (Medium Priority)
- **Domain handler extraction logic incomplete:**
  - `artx-domain-colors/src/handler.rs:19-29, 93-118` - basic extraction only
  - `artx-domain-spacing/src/handler.rs:19-30, 54-77` - basic extraction only
  - `artx-domain-typography/src/handler.rs:19-30` - functional but could be richer
  - **Impact**: Handlers don't fully leverage DTCG metadata

#### 5. Crate Organization (Low Priority)
- **Flat structure** - all crates at same level:
  ```
  crates/
    artx-domain-typography/
    artx-domain-colors/
    artx-domain-spacing/
    artx-render-css/
    artx-render-scss/
    artx-render-js/
    artx-render-json/
    artx-generate/
  ```
  - **Better**: Group by category:
  ```
  crates/
    domains/
      artx-domain-typography/
      artx-domain-colors/
      artx-domain-spacing/
    renderers/
      artx-render-css/
      artx-render-scss/
      artx-render-js/
      artx-render-json/
    generators/
      artx-generate/
  ```

#### 6. Core Module Structure (Low Priority)
- **`artx-core/src/domain/`** mixes concerns:
  - `handler.rs` - handler trait + registry types (77-123 lines of registry code)
  - `registry.rs` - thin wrappers (18 lines)
  - `handler_template.rs` - example template
  - **Better**: Move to `artx-core/src/domain/handlers/`

#### 7. TODOs (2 instances)
- `artx-cli/src/commands/convert.rs:111-126` - TODO for direct DTCG serialization
- **Impact**: Convert command still relies on legacy bridge

---

## Refactoring Roadmap

### Phase 1: Cleanup (Quick Wins)
**Effort:** 1-2 hours  
**Impact:** Remove confusion, clean artifacts

**Tasks:**
1. Clean legacy build artifacts
   ```bash
   cargo clean
   rm -rf target/debug/.fingerprint/artx-source-yaml-*
   rm -rf target/debug/libartx_source_yaml.*
   ```

2. Remove false `#[allow(dead_code)]` markers
   - `artx-cli/src/handlers.rs:12` - remove (function IS used)
   - Add clippy exceptions in Cargo.toml if needed, not inline

3. Update documentation
   - Remove references to removed artx-source-yaml in docs
   - Document migration phase status in INTERNAL.md

**Verification:**
- `cargo clean && cargo build --all` - should complete without legacy artifacts
- `cargo clippy --all` - should show no false positives

---

### Phase 2: Complete Handler Pipeline (Medium Effort)
**Effort:** 4-6 hours  
**Impact:** Remove `to_legacy_batch()` bridge, cleaner architecture

**Goal:** Make renderers accept handler output directly, eliminating lossy conversion.

**Tasks:**

1. **Update renderer trait** (`artx-core/src/ports/renderer.rs`)
   - Change `TokenRenderer` to accept `ProcessedTokens` instead of `TokenBatch`
   - OR: Add `render_processed(&self, tokens: ProcessedTokens) -> Result<String>`

2. **Update 4 renderer implementations**
   - `artx-render-css/src/lib.rs`
   - `artx-render-scss/src/lib.rs`
   - `artx-render-js/src/lib.rs`
   - `artx-render-json/src/lib.rs`
   - Each needs to deserialize `ProcessedTokens.tokens` JSON

3. **Update build command** (`artx-cli/src/commands/build.rs:95-126`)
   - Current: `handler.process() → validate() → to_legacy_batch() → render()`
   - New: `handler.process() → validate() → render_processed()`
   - Remove line 125: `let batch = to_legacy_batch(&resolved);`

4. **Update convert command** (`artx-cli/src/commands/convert.rs:111-126`)
   - Remove `to_legacy_batch()` calls
   - Implement direct DTCG → JSON/YAML serialization (resolve TODOs)

5. **Mark `to_legacy_batch()` as deprecated** (don't delete yet - may need for v0.6.0 compatibility)
   - Add `#[deprecated(since = "0.6.0", note = "Use ProcessedTokens directly")]`

**Testing:**
- `cargo test --all` - all tests pass
- `artx build` - output identical to v0.5.0 baseline
- `artx convert` - produces valid DTCG output

**Breaking Change:** No - ProcessedTokens already has domain info

---

### Phase 3: Enhance Domain Handlers (Medium Effort)
**Effort:** 6-8 hours  
**Impact:** Richer token metadata, better validation

**Tasks:**

1. **Typography handler enhancements**
   - Extract font features from `$extensions.artx`
   - Add line-height validation
   - Support letter-spacing, text-transform

2. **Colors handler enhancements**
   - Extract color modes (light/dark) from extensions
   - Support HSL, RGB validation
   - Add contrast ratio calculations

3. **Spacing handler enhancements**
   - Extract scale ratios from extensions
   - Support negative spacing
   - Add responsive breakpoint metadata

4. **Add comprehensive tests**
   - Each handler needs 10+ unit tests
   - Integration tests for handler → renderer pipeline
   - Edge cases: missing fields, invalid values

**Verification:**
- 90%+ test coverage on domain handlers
- `cargo test --all` - 150+ tests passing (currently 79)

---

### Phase 4: Reorganize Crate Structure (Optional, Low Priority)
**Effort:** 2-3 hours  
**Impact:** Cleaner organization for future growth

**Tasks:**

1. **Create category folders**
   ```bash
   mkdir -p crates/domains crates/renderers crates/generators
   ```

2. **Move crates**
   ```bash
   mv crates/artx-domain-* crates/domains/
   mv crates/artx-render-* crates/renderers/
   mv crates/artx-generate crates/generators/
   ```

3. **Update Cargo.toml workspace members**
   ```toml
   members = [
       "crates/artx-core",
       "crates/artx-parser",
       "crates/artx-cli",
       "crates/domains/artx-domain-typography",
       "crates/domains/artx-domain-colors",
       "crates/domains/artx-domain-spacing",
       "crates/renderers/artx-render-css",
       "crates/renderers/artx-render-scss",
       "crates/renderers/artx-render-js",
       "crates/renderers/artx-render-json",
       "crates/generators/artx-generate",
   ]
   ```

4. **Update import paths** (Cargo handles this automatically via workspace)

**Verification:**
- `cargo build --all` - compiles without errors
- `cargo test --all` - all tests pass
- Git history preserved: `git log --follow crates/domains/artx-domain-typography/`

**Note:** This is cosmetic - doesn't affect functionality. Only do if growing to 20+ crates.

---

### Phase 5: Refactor Core Module Structure (Optional, Low Priority)
**Effort:** 2 hours  
**Impact:** Cleaner module organization in artx-core

**Tasks:**

1. **Create handlers submodule**
   ```bash
   mkdir -p crates/artx-core/src/domain/handlers
   ```

2. **Move files**
   ```
   handler.rs → handlers/trait.rs (DomainHandler trait)
   handler_template.rs → handlers/template.rs
   registry.rs → handlers/registry.rs (or merge into trait.rs)
   ```

3. **Update mod.rs**
   ```rust
   pub mod handlers;  // instead of pub mod handler, pub mod registry
   ```

4. **Update imports** across codebase
   ```rust
   use artx_core::domain::handlers::{DomainHandler, DomainRegistry};
   ```

**Verification:**
- `cargo build --all` - compiles
- `cargo test --all` - passes
- No breaking changes for external crates

---

## Priority Matrix

| Phase | Priority | Effort | Impact | Timeline |
|-------|----------|--------|--------|----------|
| Phase 1: Cleanup | 🔴 High | 1-2h | High | Now |
| Phase 2: Handler Pipeline | 🟠 High | 4-6h | High | v0.6.0 |
| Phase 3: Enhanced Handlers | 🟡 Medium | 6-8h | Medium | v0.7.0 |
| Phase 4: Crate Reorganization | 🟢 Low | 2-3h | Low | v1.0.0 |
| Phase 5: Core Refactor | 🟢 Low | 2h | Low | v1.0.0 |

---

## Recommendation

**For v0.6.0 Release:**
1. ✅ Phase 1: Cleanup (do now)
2. ✅ Phase 2: Complete Handler Pipeline (removes technical debt)

**Defer to later:**
- Phase 3: v0.7.0 (when adding more domains: shadows, borders)
- Phase 4-5: v1.0.0 (before stable release)

---

## Code Quality Metrics

### Current State (v0.5.0)
| Metric | Status |
|--------|--------|
| Crates | 11 (clean) |
| Rust files | 45 |
| Module docs | 45/45 (100%) ✅ |
| Clippy warnings | 0 ✅ |
| Tests | 79 passing ✅ |
| Test coverage | ~60% (estimate) |
| Dead code markers | 6 ⚠️ |
| TODOs | 2 ⚠️ |
| Legacy bridge | Active ⚠️ |

### Target State (v0.6.0)
| Metric | Target |
|--------|--------|
| Dead code markers | 0 |
| TODOs | 0 |
| Legacy bridge | Deprecated |
| Test coverage | 70%+ |
| Tests | 100+ |

---

## Implementation Notes

### Breaking Changes
- Phase 2 is **NOT breaking** - ProcessedTokens already exists
- Phase 4-5 are **NOT breaking** - only internal organization

### Migration Strategy
- Keep `to_legacy_batch()` deprecated but functional until v0.7.0
- Add feature flag `legacy-bridge` (default: off)
- Users can opt-in if needed for compatibility

### Testing Strategy
- Baseline output comparison before/after Phase 2
- Golden master testing: freeze v0.5.0 output, compare v0.6.0
- Integration tests for each refactoring phase

---

## Conclusion

**Verdict:** The codebase is **in good shape** for v0.5.0, but needs Phase 1+2 cleanup before v0.6.0.

**Key Takeaways:**
1. Structure is solid, organization is consistent
2. Migration bridge is main technical debt
3. Handler implementations need depth (Phase 3)
4. Reorganization (Phase 4-5) is cosmetic, low priority

**Next Steps:**
1. Implement Phase 1 (cleanup) immediately
2. Plan Phase 2 (handler pipeline) for v0.6.0
3. Defer Phase 3-5 to future releases

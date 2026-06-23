# Phase 2: Complete Handler Pipeline (v0.6.0 Preparation)

## Status: Phase 2.1 ✅ COMPLETE, Phase 2.2-2.5 IN PROGRESS

Date: 2026-06-23

---

## Phase 2.1: Deprecation ✅ (Commit: c540341)

**Status:** COMPLETE

- ✅ Mark `to_legacy_batch()` as deprecated (since = "0.6.0")
- ✅ Document removal path (v0.7.0)
- ✅ Suppress deprecation warnings at call sites
- ✅ All 74 tests passing
- ✅ Examples work identically to v0.5.0

**Impact:** Signals migration path to users and future developers

---

## Phase 2.2-2.5: Renderer & Serialization Refactoring

### Current Architecture (v0.5.0)

```
YAML source
    ↓
parse_file() → RawTokenBatch
    ↓
resolve_batch() → ResolvedTokenBatch
    ↓
handlers → validate() → (warnings only)
    ↓
to_legacy_batch() ← DEPRECATED BRIDGE
    ↓
render() → (4 renderers accept TokenBatch)
    ↓
Output files (CSS, SCSS, JS, JSON)
```

### Target Architecture (v0.6.0+)

```
YAML source
    ↓
parse_file() → RawTokenBatch
    ↓
resolve_batch() → ResolvedTokenBatch
    ↓
handlers → process() + validate() → ProcessedTokens
    ↓
render_processed() ← DIRECT (no bridge)
    ↓
Output files (CSS, SCSS, JS, JSON)
```

### Phase 2.2: Add ProcessedTokens Rendering Support

**Effort:** 1-2 hours

**Tasks:**

1. Add `render_processed()` method to TokenRenderer trait
   ```rust
   pub trait TokenRenderer {
       fn render(&self, batch: &TokenBatch, ...) -> Result<String>;
       fn render_processed(&self, tokens: &ProcessedTokens, ...) -> Result<String>;
       // ...
   }
   ```

2. Implement `render_processed()` in each renderer
   - artx-render-css
   - artx-render-scss
   - artx-render-js
   - artx-render-json
   
   Each renderer must:
   - Accept ProcessedTokens input
   - Deserialize the `tokens` JSON field
   - Generate output identical to old path
   - Support domain-specific metadata from `metadata` HashMap

**Testing Strategy:**
- Golden master tests comparing `render()` vs `render_processed()` outputs
- Both paths must produce identical files
- No breaking changes to output format

**Blockers:** None - can implement in parallel with build.rs changes

---

### Phase 2.3: Update Build Command

**Effort:** 1-2 hours

**Tasks:**

1. Refactor `build_domain()` to use handler output directly
   ```rust
   // Current (deprecated):
   let batch = to_legacy_batch(&resolved);
   let output = renderer.render(&batch, ...)?;
   
   // Target (Phase 2.3):
   let handler = registry.get(domain_name)?;
   let processed = handler.process(resolved, &naming)?;
   handler.validate(&processed)?;
   let output = renderer.render_processed(&processed, ...)?;
   ```

2. Update domain processing:
   - Initialize handler registry
   - Get handler for domain
   - Call handler.process() (not just validate())
   - Pass ProcessedTokens to renderer

3. Remove deprecated `to_legacy_batch()` import
   - Keep function available for convert command (Phase 2.4)
   - Remove import from build.rs

**Testing:**
- All output must match golden master
- `artx build` produces identical files
- Examples (minimal, extended) generate correct output

**Blockers:** Requires Phase 2.2 complete (render_processed exists)

---

### Phase 2.4: Update Convert Command

**Effort:** 1-2 hours

**Tasks:**

1. Implement direct DTCG serialization
   ```rust
   fn serialize_json(batch: &ResolvedTokenBatch) -> Result<String> {
       // Option A: Add #[derive(Serialize)] to ResolvedTokenBatch
       serde_json::to_string_pretty(batch)
       
       // Option B: Manually build DTCG-compliant structure
       let dtcg_object = build_dtcg_json(&batch);
       serde_json::to_string_pretty(&dtcg_object)
   }
   ```

2. Remove dependency on `to_legacy_batch()` for serialization
   - ResolvedTokenBatch contains DTCG tokens natively
   - No need for bridge conversion
   - Preserve all DTCG metadata

3. Implement YAML serialization identically

**Testing:**
- Convert JSON output is valid DTCG 2025.10
- Convert YAML output is valid DTCG 2025.10
- Round-trip: JSON → parse → convert → JSON (identity)

**Blockers:**
- Requires adding Serialize derive to ResolvedTokenBatch
- OR: Requires custom serializer for DTCG format

---

### Phase 2.5: Golden Master Tests

**Effort:** 1 hour

**Tasks:**

1. Capture v0.5.0 golden master outputs
   - SHA256 hash each output file
   - Store in test artifacts
   - Document baseline

2. Implement integration tests
   - Run build on minimal example
   - Compare output to golden master (file-by-file)
   - Verify sizes and content match exactly

3. Add regression test suite
   - CSS output test
   - SCSS output test
   - JS output test
   - JSON output test
   - Convert JSON test
   - Convert YAML test

**Implementation:**
```rust
#[test]
fn test_css_output_parity() {
    // Build and capture output
    let output = run_build("examples/minimal", "css")?;
    
    // Compare to golden master
    let golden = read_golden_master("css_output");
    assert_eq!(
        hash_content(&output),
        hash_content(&golden),
        "CSS output changed - potential regression"
    );
}
```

**Verification:**
- All golden master tests pass
- Output files are byte-for-byte identical
- No regressions across all formats

---

## Implementation Priority

| Phase | Status | Effort | Priority | Deadline |
|-------|--------|--------|----------|----------|
| 2.1 | ✅ Done | 15min | 🔴 High | DONE |
| 2.2 | ⏳ Ready | 1-2h | 🔴 High | Now |
| 2.3 | ⏳ Blocked on 2.2 | 1-2h | 🔴 High | After 2.2 |
| 2.4 | ⏳ Ready | 1-2h | 🟠 Medium | After 2.3 |
| 2.5 | ⏳ Ready | 1h | 🟡 Low | Final |

**Critical Path:** 2.1 → 2.2 → 2.3 → 2.4 → 2.5
**Total Effort:** ~5-6 hours
**Parallel Tracks:** 2.2 and 2.4 can proceed independently (2.5 depends on all)

---

## Success Criteria

✅ **Functional Correctness**
- All 74 existing tests pass
- All 3 new output parity tests pass
- Examples generate identical output
- No compiler warnings

✅ **Technical Debt**
- `to_legacy_batch()` marked deprecated
- Renderers accept ProcessedTokens directly
- Handler pipeline active in build command
- No lossy conversions

✅ **Migration Path Clear**
- Documentation explains v0.6.0 → v0.7.0 roadmap
- Deprecated APIs have clear replacements
- Users understand removal timeline

✅ **Ready for v0.6.0 Release**
- Handler pipeline complete
- Legacy bridge deprecated
- Performance maintained or improved
- Output identical to v0.5.0

---

## Risk Assessment

| Risk | Likelihood | Impact | Mitigation |
|------|-----------|--------|------------|
| Output regression | Low | High | Golden master tests |
| Renderer deserialization bugs | Medium | High | Comprehensive testing |
| Handler metadata loss | Low | Medium | Schema validation |
| Performance degradation | Low | Medium | Benchmarking |

---

## Post-Phase 2 (v0.7.0+)

After Phase 2 is complete, the following are possible:

1. **Remove to_legacy_batch()** (v0.7.0)
   - No longer needed
   - All code paths use new handler pipeline
   - Cleaner codebase

2. **Phase 3: Enhanced Domain Handlers**
   - Richer metadata extraction
   - Better validation
   - Support for future domains (Shadows, Borders, Effects)

3. **Phase 4: Crate Organization**
   - Reorganize into domains/, renderers/, generators/
   - Cosmetic change for future growth

4. **Phase 5: Core Module Refactor**
   - Move handler trait to handlers/ submodule
   - Cleaner organization

---

## Notes

- Phase 2 is NON-BREAKING for end users
- CLI interface unchanged
- Output format unchanged
- Internal refactoring only

- Phase 2.1 is COMPLETE - deprecation in place
- Phase 2.2-2.5 can proceed with confidence
- All tests ensure no regressions

---

**Next Action:** Begin Phase 2.2 (Add render_processed() to trait and renderers)

# Domain-Specific Architecture Refactor — Implementation Roadmap

**Status:** Ready for implementation  
**Target:** v0.5.0  
**Priority:** HIGH (foundational)  
**Estimated effort:** 20-25 hours across 5 phases  

## Overview

Refactor Artx from **generic domain pipeline** → **domain-specific handlers** to support future growth (Shadows, Borders, Theming, etc.).

Current blocker: `to_legacy_batch()` bridge loses domain information, making advanced features impossible.

**End goal:** Domain-specific crates (Typography, Colors, Spacing) with zero breaking changes to CLI interface.

---

## Phase 1: Create Domain Handler Trait & Infrastructure

**Duration:** 3-4 hours  
**Blocking:** All other phases  
**Risk:** Low (additive, no breaking changes)

### Goals
1. Define `DomainHandler` trait contract
2. Create domain handler registry
3. Add compile-time domain selection
4. Keep existing code path intact (feature-gated)

### Tasks

#### 1.1 Create `artx-core/src/domain/handler.rs`
**File:** `packages/artx-cli/crates/artx-core/src/domain/handler.rs` (NEW)

```rust
//! Domain-specific handler trait for extensible architecture.

use std::collections::HashMap;
use crate::domain::dtcg::ResolvedTokenBatch;
use crate::domain::naming::TokenNaming;

/// Domain handler contract — all domains must implement.
pub trait DomainHandler: Send + Sync {
    /// Domain name (e.g., "typography", "colors", "spacing")
    fn name(&self) -> &'static str;
    
    /// Parse and process domain-specific tokens
    fn process(
        &self,
        resolved: ResolvedTokenBatch,
        naming: &TokenNaming,
    ) -> anyhow::Result<ProcessedTokens>;
    
    /// Validate domain-specific constraints
    fn validate(&self, tokens: &ProcessedTokens) -> anyhow::Result<()>;
}

/// Output of domain processing — can be domain-specific
#[derive(Debug, Clone)]
pub struct ProcessedTokens {
    /// Domain name
    pub domain: String,
    /// Processed tokens (JSON representation for flexibility)
    pub tokens: serde_json::Value,
    /// Metadata (viewports, scales, etc.)
    pub metadata: HashMap<String, String>,
}

/// Registry of available domain handlers
pub struct DomainRegistry {
    handlers: HashMap<String, Box<dyn DomainHandler>>,
}

impl DomainRegistry {
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
        }
    }
    
    pub fn register(&mut self, handler: Box<dyn DomainHandler>) {
        self.handlers.insert(handler.name().to_string(), handler);
    }
    
    pub fn get(&self, name: &str) -> Option<&dyn DomainHandler> {
        self.handlers.get(name).map(|b| b.as_ref())
    }
}
```

**Checklist:**
- [ ] File created with DomainHandler trait
- [ ] ProcessedTokens struct defined
- [ ] DomainRegistry implemented
- [ ] Compiled without warnings

#### 1.2 Update `artx-core/src/domain/mod.rs`
**File:** `packages/artx-cli/crates/artx-core/src/domain/mod.rs`

```rust
pub mod dtcg;
pub mod errors;
pub mod format;
pub mod handler;      // NEW
pub mod models;
pub mod naming;
pub mod resolver;
```

**Checklist:**
- [ ] handler module exported
- [ ] artx-core compiles

#### 1.3 Create Feature Gate in Cargo.toml
**File:** `packages/artx-cli/crates/artx-core/Cargo.toml`

```toml
[features]
default = ["generic-domains"]
generic-domains = []      # Use generic pipeline (backward compatible)
domain-handlers = []      # Use domain-specific handlers (new)
```

**Checklist:**
- [ ] Feature added to Cargo.toml
- [ ] Can compile with `--features domain-handlers`
- [ ] Default behavior unchanged

#### 1.4 Create Domain Handler Example (Template)
**File:** `packages/artx-cli/crates/artx-core/src/domain/handler_template.rs` (TEMPLATE)

```rust
//! Template for implementing domain handlers.

use super::handler::{DomainHandler, ProcessedTokens};
use crate::domain::dtcg::ResolvedTokenBatch;
use crate::domain::naming::TokenNaming;

/// Example: CustomDomainHandler
/// Copy this structure when implementing a new domain handler.
pub struct ExampleDomainHandler;

impl DomainHandler for ExampleDomainHandler {
    fn name(&self) -> &'static str {
        "example"
    }
    
    fn process(
        &self,
        resolved: ResolvedTokenBatch,
        naming: &TokenNaming,
    ) -> anyhow::Result<ProcessedTokens> {
        // 1. Extract tokens from ResolvedTokenBatch
        // 2. Apply domain-specific logic
        // 3. Return ProcessedTokens
        
        todo!("Implement domain-specific processing")
    }
    
    fn validate(&self, tokens: &ProcessedTokens) -> anyhow::Result<()> {
        // 1. Validate domain constraints
        // 2. Return error if invalid
        
        Ok(())
    }
}
```

**Checklist:**
- [ ] Template created (commented out, not compiled)
- [ ] Clear instructions for implementers

### Testing (Phase 1)

**File:** `packages/artx-cli/crates/artx-core/tests/domain_handler_test.rs` (NEW)

```rust
#[test]
fn test_domain_registry_basic() {
    use artx_core::domain::handler::DomainRegistry;
    
    let mut registry = DomainRegistry::new();
    assert!(registry.get("typography").is_none());
}
```

**Checklist:**
- [ ] Registry tests pass
- [ ] Handler trait compiles correctly
- [ ] Can create test implementations

---

## Phase 2: Implement Typography Handler

**Duration:** 5-6 hours  
**Depends on:** Phase 1  
**Risk:** Medium (refactors existing code, but behind feature gate)

### Goals
1. Create `artx-domain-typography` crate
2. Implement `DomainHandler` for typography
3. Extract scale computation logic
4. Add typography-specific validation
5. Test with existing examples

### Tasks

#### 2.1 Create Typography Crate Structure
**Command:**
```bash
cd /Users/akuthe01/Development/Internal/artx/packages/artx-cli/crates
cargo new artx-domain-typography --lib
```

**Files to create:**
- `artx-domain-typography/Cargo.toml`
- `artx-domain-typography/src/lib.rs`
- `artx-domain-typography/src/handler.rs`
- `artx-domain-typography/src/models.rs`
- `artx-domain-typography/src/generator.rs` (existing logic)
- `artx-domain-typography/src/naming.rs`

**Checklist:**
- [ ] Crate created with proper structure
- [ ] Cargo.toml includes dependencies (artx-core, artx-generate, serde)

#### 2.2 Define Typography-Specific Models
**File:** `artx-domain-typography/src/models.rs` (NEW)

```rust
//! Typography-specific token models.

use serde::{Serialize, Deserialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypographyToken {
    pub name: String,
    pub group: String,
    pub step: i32,
    pub responsive: HashMap<String, f64>,
    pub font_family: String,
    pub font_weight: u32,
    pub font_size: String,
    pub line_height: String,
    pub letter_spacing: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TypographyTokenBatch {
    pub tokens: Vec<TypographyToken>,
    pub viewports: Vec<String>,
}
```

**Checklist:**
- [ ] Models match existing TypographyValue structure
- [ ] Comprehensive enough for future enhancements

#### 2.3 Implement Typography DomainHandler
**File:** `artx-domain-typography/src/handler.rs` (NEW)

```rust
//! Typography domain handler — handles font scales and responsive sizing.

use artx_core::domain::handler::{DomainHandler, ProcessedTokens};
use artx_core::domain::dtcg::ResolvedTokenBatch;
use artx_core::domain::naming::TokenNaming;
use super::models::TypographyToken;

pub struct TypographyHandler;

impl DomainHandler for TypographyHandler {
    fn name(&self) -> &'static str {
        "typography"
    }
    
    fn process(
        &self,
        resolved: ResolvedTokenBatch,
        naming: &TokenNaming,
    ) -> anyhow::Result<ProcessedTokens> {
        // 1. Extract typography tokens from resolved batch
        // 2. Apply scale computation (if configured)
        // 3. Build responsive font sizes
        // 4. Return ProcessedTokens with typography data
        
        let tokens = serde_json::to_value(vec![])?; // TODO: implement
        
        Ok(ProcessedTokens {
            domain: "typography".to_string(),
            tokens,
            metadata: Default::default(),
        })
    }
    
    fn validate(&self, tokens: &ProcessedTokens) -> anyhow::Result<()> {
        // Validate typography constraints:
        // - Font weights are valid (100, 200, ..., 900)
        // - Font sizes are positive
        // - Line heights are positive
        
        Ok(())
    }
}
```

**Checklist:**
- [ ] Implements DomainHandler trait
- [ ] Compiles with artx-core
- [ ] Ready for detailed implementation

#### 2.4 Move Scale Computation Logic
**File:** `artx-domain-typography/src/generator.rs`

**Action:** Copy relevant logic from `artx-generate/src/lib.rs`:
- `TypographyGenerator` struct
- Scale computation functions
- Responsive multiplier logic

**Checklist:**
- [ ] Scale generation functions moved
- [ ] Dependencies updated (artx-generate removed from this crate)
- [ ] Existing tests updated

#### 2.5 Add Typography-Specific Naming
**File:** `artx-domain-typography/src/naming.rs`

```rust
//! Typography-specific token naming rules.

pub fn format_typography_token_name(
    prefix: &str,
    group: &str,
    property: &str,
    viewport: Option<&str>,
) -> String {
    match viewport {
        Some(vp) => format!(
            "{}-type-{}-{}-{}",
            prefix, group, property, vp
        ),
        None => format!(
            "{}-type-{}-{}",
            prefix, group, property
        ),
    }
}
```

**Checklist:**
- [ ] Matches current naming scheme
- [ ] Handles responsive naming

#### 2.6 Update Workspace Cargo.toml
**File:** `packages/artx-cli/crates/Cargo.toml`

Add to workspace members:
```toml
[workspace]
members = [
    "artx-cli",
    "artx-core",
    "artx-domain-typography",  # NEW
    "artx-generate",
    ...
]
```

**Checklist:**
- [ ] New crate added to workspace
- [ ] `pnpm build` works

### Testing (Phase 2)

**File:** `artx-domain-typography/tests/integration_test.rs` (NEW)

```rust
#[test]
fn test_typography_handler() {
    // 1. Create sample DTCG tokens
    // 2. Create TypographyHandler
    // 3. Process tokens
    // 4. Validate output
}
```

**Checklist:**
- [ ] Tests pass with minimal example
- [ ] Handler produces correct output

---

## Phase 3: Implement Colors Handler

**Duration:** 4-5 hours  
**Depends on:** Phase 1  
**Parallel with:** Phase 2 OK

### Goals
1. Create `artx-domain-colors` crate
2. Implement `DomainHandler` for colors
3. Add palette management
4. Add light/dark theme support (optional v0.5.1)
5. Add color validation

### Tasks

#### 3.1 Create Colors Crate Structure
**Command:**
```bash
cd /Users/akuthe01/Development/Internal/artx/packages/artx-cli/crates
cargo new artx-domain-colors --lib
```

**Files:**
- `artx-domain-colors/Cargo.toml`
- `artx-domain-colors/src/lib.rs`
- `artx-domain-colors/src/handler.rs`
- `artx-domain-colors/src/models.rs`
- `artx-domain-colors/src/palette.rs`
- `artx-domain-colors/src/validator.rs`

**Checklist:**
- [ ] Crate created
- [ ] Dependencies: artx-core, serde, regex (for hex validation)

#### 3.2 Define Color-Specific Models
**File:** `artx-domain-colors/src/models.rs`

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorToken {
    pub name: String,
    pub group: String,
    pub value: String,  // Hex, rgb, hsl, etc.
    pub semantic: Option<String>,  // "success", "error", "warning", etc.
}

#[derive(Debug, Clone)]
pub struct ColorPalette {
    pub name: String,
    pub tokens: Vec<ColorToken>,
}
```

**Checklist:**
- [ ] Models defined
- [ ] Support semantic color naming

#### 3.3 Implement Colors DomainHandler
**File:** `artx-domain-colors/src/handler.rs`

**Similar to Phase 2.3, but:**
- Extract color tokens from DTCG
- Apply color transformations (lightness, saturation)
- Build semantic mappings
- Validate hex codes

**Checklist:**
- [ ] DomainHandler implemented
- [ ] Validates color values

#### 3.4 Add Color Validator
**File:** `artx-domain-colors/src/validator.rs`

```rust
pub fn validate_color(value: &str) -> Result<()> {
    // Validate hex: #RRGGBB or #RRGGBBAA
    // Validate rgb(): rgb(r, g, b)
    // Validate hsl(): hsl(h, s%, l%)
}

pub fn validate_semantic_name(name: &str) -> Result<()> {
    // Ensure semantic colors follow conventions
    // e.g., "success", "error", "warning", "info"
}
```

**Checklist:**
- [ ] Validators implemented and tested
- [ ] Reject invalid color values

### Testing (Phase 3)

**Checklist:**
- [ ] Color validation tests pass
- [ ] Handler processes color tokens correctly
- [ ] Semantic color mapping works

---

## Phase 4: Implement Spacing Handler

**Duration:** 2-3 hours  
**Depends on:** Phase 1  
**Parallel with:** Phase 2-3

### Goals
1. Create `artx-domain-spacing` crate
2. Implement `DomainHandler` for spacing
3. Add scale preset support
4. Minimal implementation (straightforward)

### Tasks

#### 4.1 Create Spacing Crate
**Command:**
```bash
cargo new artx-domain-spacing --lib
```

**Files:**
- `artx-domain-spacing/src/handler.rs`
- `artx-domain-spacing/src/models.rs`
- `artx-domain-spacing/src/scales.rs`

**Checklist:**
- [ ] Crate created with minimal structure

#### 4.2 Implement Spacing Handler
**File:** `artx-domain-spacing/src/handler.rs`

**Similar to colors (static values, no computation):**
- Extract spacing tokens
- Build scale presets (4px, 8px multiples)
- Return ProcessedTokens

**Checklist:**
- [ ] Handler implemented
- [ ] Produces correct output

---

## Phase 5: Integration & Cleanup

**Duration:** 3-4 hours  
**Depends on:** Phases 2, 3, 4

### Goals
1. Wire domain handlers into build.rs
2. Migrate build.rs to use new pipeline
3. Remove old bridge code (`to_legacy_batch`)
4. Add tests across all domains
5. Update documentation

### Tasks

#### 5.1 Create Domain Handler Initialization
**File:** `artx-cli/src/domain_registry.rs` (NEW)

```rust
//! Initialize and register domain handlers.

use artx_core::domain::handler::DomainRegistry;
use artx_domain_typography::TypographyHandler;
use artx_domain_colors::ColorsHandler;
use artx_domain_spacing::SpacingHandler;

pub fn create_registry() -> DomainRegistry {
    let mut registry = DomainRegistry::new();
    registry.register(Box::new(TypographyHandler));
    registry.register(Box::new(ColorsHandler));
    registry.register(Box::new(SpacingHandler));
    registry
}
```

**Checklist:**
- [ ] Registry initialization works
- [ ] All handlers registered

#### 5.2 Update build.rs to Use New Pipeline
**File:** `artx-cli/src/commands/build.rs`

**Changes:**
```rust
// OLD:
let batch = to_legacy_batch(&resolved);

// NEW:
let handler = registry.get(&domain.subject)?;
let processed = handler.process(resolved, &naming)?;
handler.validate(&processed)?;
```

**Checklist:**
- [ ] Build command uses new handlers
- [ ] Existing tests pass
- [ ] Output identical to old pipeline

#### 5.3 Benchmark & Performance Testing
**File:** `packages/artx-cli/benches/domain_performance.rs` (NEW)

```rust
#[bench]
fn bench_typography_build(b: &mut Bencher) {
    // Benchmark typography processing
}

#[bench]
fn bench_colors_build(b: &mut Bencher) {
    // Benchmark colors processing
}
```

**Checklist:**
- [ ] No performance regression
- [ ] Document benchmarks

#### 5.4 Cleanup Old Code
**Actions:**
- [ ] Remove `to_legacy_batch()` from dtcg.rs
- [ ] Remove generic TokenBatch (if unused)
- [ ] Update mod.rs exports
- [ ] Run clippy: no warnings

**Checklist:**
- [ ] Old bridge code removed
- [ ] `cargo clippy --all -- -D warnings` passes
- [ ] All tests pass

#### 5.5 Update Documentation
**Files to update:**
- [ ] `docs/INTERNAL.md` — New domain architecture
- [ ] `docs/api/domain-architecture.mdx` — Handler trait docs
- [ ] `README.md` — Architecture overview
- [ ] `.prompt/prompt-context.md` — Update status

**Checklist:**
- [ ] Architecture documented
- [ ] Handler interface documented
- [ ] Example of adding new domain provided

---

## Validation & Testing Strategy

### Unit Tests (Per Phase)
- **Phase 1:** Handler trait tests
- **Phase 2:** Typography-specific tests
- **Phase 3:** Color validation tests
- **Phase 4:** Spacing token tests
- **Phase 5:** Integration tests across all domains

### Integration Tests
**File:** `packages/artx-cli/tests/domain_integration.rs` (NEW)

```rust
#[test]
fn test_build_typography() {
    // Load typography config
    // Run build command
    // Verify output matches baseline
}

#[test]
fn test_build_colors() { /* ... */ }

#[test]
fn test_build_spacing() { /* ... */ }

#[test]
fn test_build_all_domains() {
    // Load full config with all domains
    // Run build
    // Verify all domains processed
}
```

### Regression Testing
- Run against existing examples (minimal, react)
- Verify output byte-for-byte identical to v0.4.1
- Benchmark performance: no regression allowed

### Feature Gate Testing
- Compile with `--features generic-domains` (old)
- Compile with `--features domain-handlers` (new)
- Both should work identically

---

## Rollout Plan

### v0.5.0-alpha
- Implement Phase 1-3 (Foundation + Typography + Colors)
- Feature-gated behind `domain-handlers` flag
- Internal testing only

### v0.5.0-beta
- Complete Phase 4 (Spacing)
- Integration testing
- Document new architecture
- Call for feedback

### v0.5.0 Release
- Phase 5: Cleanup, remove old bridge
- Update all docs
- New domain architecture primary
- v0.4.1 LTS support for 6 months

---

## Success Criteria (Definition of Done)

- ✅ All 3 domain handlers implemented and tested
- ✅ Build command output identical to v0.4.1
- ✅ No performance regression (bench results documented)
- ✅ No breaking changes to CLI interface
- ✅ Architecture documented
- ✅ Handler template provided for future domains
- ✅ Tests pass: `cargo test --all`
- ✅ No clippy warnings: `cargo clippy --all -- -D warnings`
- ✅ Example of adding new domain (Shadow) documented

---

## Risk Mitigation

| Risk | Mitigation |
|------|-----------|
| Breaking changes | Feature gates keep old code path |
| Regression in output | Byte-for-byte comparison tests |
| Performance hit | Benchmarking at each phase |
| Coupling between domains | Trait abstraction enforces isolation |
| Build complexity | Incremental phases with checkpoints |

---

## Dependencies Graph

```
Phase 1 (Handler Trait)
    ├─→ Phase 2 (Typography)
    ├─→ Phase 3 (Colors)
    ├─→ Phase 4 (Spacing)
    └─→ Phase 5 (Integration) ← Depends on 2, 3, 4
```

**Can parallelize:** Phases 2, 3, 4 can be worked on simultaneously after Phase 1.

---

## Estimated Timeline

| Phase | Hours | Duration | Start | End |
|-------|-------|----------|-------|-----|
| 1 | 3-4 | 1 day | Day 1 | Day 1 |
| 2 | 5-6 | 1-2 days | Day 2 | Day 3 |
| 3 | 4-5 | 1 day | Day 2 | Day 3 |
| 4 | 2-3 | 1 day | Day 2 | Day 2 |
| 5 | 3-4 | 1-2 days | Day 4 | Day 5 |
| **Total** | **20-25** | **5-6 days** | — | — |

**With parallel work (Phases 2-4 simultaneous): 3-4 days total**

---

## Resources

- **Architecture plan:** `architecture-refactor-plan.md`
- **Current code:** `packages/artx-cli/crates/artx-core/src/domain/`
- **Examples:** `examples/minimal/`, `examples/react/`
- **Tests:** `packages/artx-cli/tests/`

---

## Notes for Implementer

1. **Start with Phase 1** — It's the foundation
2. **Keep existing code intact** — Feature gates protect backward compatibility
3. **Test incrementally** — Each phase should compile and test
4. **Document as you go** — Especially domain handler examples
5. **Benchmark regularly** — Catch performance issues early
6. **Ask for clarification** if any phase is unclear

---

## Questions to Clarify Before Starting

- [ ] Can Phases 2-4 be worked on in parallel by different people?
- [ ] Should we maintain v0.4.1 LTS or upgrade all users to v0.5.0?
- [ ] Any domains beyond Shadow/Border planned for near future?
- [ ] Timeline: v0.5.0 target date?

# Artx v1.0 Architecture Refactoring Plan

> **Goal:** Transform Artx from a flat collection of `artx-*` crates into a clean Hexagonal Architecture (Ports & Adapters) with an agnostic token model at its core — scalable, extensible, and future-proof for GUI and plugin support.
>
> **Constraint:** Current functionality (93 tests, all output formats, full install pipeline) must never break.
>
> **Progress:** Phases 1-8.2 complete ✅

---

## Table of Contents

1. [Architecture Vision](#1-architecture-vision)
2. [Current State](#2-current-state)
3. [Phase 1: Structural Rename — ✅ DONE](#phase-1-structural-rename--done)
4. [Phase 2: Merge Domains into Core — ✅ DONE](#phase-2-merge-domains-into-core--done)
5. [Phase 3: Agnostic Token Model](#phase-3-agnostic-token-model)
6. [Phase 4: Inbound Port & Adapter Pattern](#phase-4-inbound-port--adapter-pattern)
7. [Phase 5: Clean Outbound Adapters](#phase-5-clean-outbound-adapters)
8. [Phase 5.5: Outbound Adapter Taxonomy](#phase-55-outbound-adapter-taxonomy)
9. [Phase 6: Remove Legacy Bridge](#phase-6-remove-legacy-bridge)
10. [Phase 6.1: Typed ProcessedTokens Hardening](#phase-61-typed-processedtokens-hardening)
11. [Phase 7: DTCG JSON Schema Input](#phase-7-dtcg-json-schema-input)
12. [Phase 8: Value Expression AST](#phase-8-value-expression-ast)
13. [Phase 8.1: Expression Evaluation Engine](#phase-81-expression-evaluation-engine)
14. [Phase 8.2: Parser/Evaluator Unification](#phase-82-parserevaluator-unification)
15. [Dependency Graph](#dependency-graph)
16. [File-by-File Migration Map](#file-by-file-migration-map)
17. [Test Strategy](#test-strategy)
18. [Future Roadmap](#future-roadmap)

---

## 1. Architecture Vision

### Target: Hexagonal Token Transformation Engine

```
                    INBOUND ADAPTERS                    CORE                         OUTBOUND ADAPTERS

               ┌──────────────────────┐     ┌───────────────────────┐     ┌──────────────────────┐
               │  adapter-dtcg        │     │                       │     │  adapter-css         │
  YAML file ──▶│  (YAML + JSON)       │────▶│   Token Model         │────▶│  (CSS custom props)  │──▶ tokens.css
               │  impl TokenSource    │     │   (agnostic)          │     │  impl TokenRenderer  │
               └──────────────────────┘     │                       │     └──────────────────────┘
               ┌──────────────────────┐     │   Resolver            │     ┌──────────────────────┐
  JSON file ──▶│  adapter-dtcg        │────▶│   (aliases, refs)     │────▶│  adapter-scss        │──▶ tokens.scss
               │  (same crate)        │     │                       │     │  impl TokenRenderer  │
               └──────────────────────┘     │   Domain Handlers     │     └──────────────────────┘
               ┌──────────────────────┐     │   ├── typography      │     ┌──────────────────────┐
               │  adapter-generator   │────▶│   ├── colors          │────▶│  adapter-js          │──▶ tokens.mjs
               │  (scale presets)     │     │   └── spacing         │     │  impl TokenRenderer  │
               │  impl TokenSource   │     │                       │     └──────────────────────┘
               └──────────────────────┘     │   Naming              │     ┌──────────────────────┐
               ┌ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┐    │   (pattern system)    │────▶│  adapter-json        │──▶ tokens.json
               │  adapter-figma       │────▶│                       │     │  impl TokenRenderer  │
               │  (future)            │     │   Ports (traits)      │     └──────────────────────┘
               └ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┘    │   ├── TokenSource     │     ┌ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┐
               ┌ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┐    │   └── TokenRenderer   │────▶│  adapter-tailwind    │
               │  adapter-style-dict  │────▶│                       │     │  (future)            │
               │  (future)            │     └───────────────────────┘     └ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┘
               └ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┘

                                                 ▲
                                                 │
                                         ┌───────┴────────┐
                                         │ CLI / GUI      │
                                         │ (application   │
                                         │  shell)        │
                                         └────────────────┘
```

### Key Principles

1. **Core knows nothing about formats** — no DTCG, no CSS, no JSON in the core
2. **Ports are traits** — `TokenSource` (inbound), `TokenRenderer` (outbound)
3. **Adapters are replaceable** — swap DTCG parser for Figma adapter without touching core
4. **Domains are part of core** — typography/colors/spacing logic is pure business logic
5. **One model to rule them all** — single agnostic `TokenRegistry` flows through the entire pipeline
6. **Renderer is one outbound adapter type** — outbound is broader than file generation

### Adapter Taxonomy Initiative (naming + future scope)

To keep the architecture scalable beyond a transpiler, use this language consistently:

- **Inbound adapters** = where token data/commands come from (`TokenSource`)
  - Today: DTCG parser (YAML/JSON), generator
  - Future: Figma, Style Dictionary, API input, GUI input, watch events
- **Outbound adapters** = where processed results go
  - **Renderer adapters** (current): CSS, SCSS, JS, JSON file artifacts
  - **Non-rendering outbound adapters** (future): API response adapter, persistence/storage adapter, sync/publish adapter, reporting/telemetry adapter

Decision: keep `TokenRenderer` as the renderer-specific outbound port for now; introduce additional outbound ports when the first non-rendering outbound adapter is implemented.

---

## 2. Current State

### Crate Structure (after Phases 1-2)

```
packages/artx-cli/crates/
├── core/              (artx-core — domain model, ports, domain handlers)
│   └── src/domain/
│       ├── typography/   (TypographyHandler + models)
│       ├── colors/       (ColorsHandler + models)
│       └── spacing/      (SpacingHandler + models)
├── cli/               (artx-cli — CLI entry point, commands)
├── parser/            (parser — DTCG JSON/YAML parsing)
├── generator/         (generator — scale preset generation)
└── renderer/
    ├── css/           (renderer-css — CSS custom properties)
    ├── scss/          (renderer-scss — SCSS variables)
    ├── js/            (renderer-js — ES module exports)
    └── json/          (renderer-json — structured JSON)
```

**8 crates total. 93 tests passing.**

### What's Good ✅

- `DomainHandler` trait is well-designed (process + validate)
- `TokenRenderer` trait with render context works
- DTCG types in `dtcg.rs` are mostly format-agnostic already (Token, TokenValue, TokenType)
- Resolver handles aliases and circular detection correctly
- Naming system is clean and extensible
- Parser already supports both JSON and YAML
- Domain handlers now live inside core (clean hexagonal boundary)
- Crate folder structure is clean and grouped

### What Still Needs Fixing ❌

| Problem | Location | Impact |
|---------|----------|--------|
| DTCG types live in core as `dtcg.rs` | `core/src/domain/dtcg.rs` | Core knows about DTCG naming |
| Legacy `Token`/`TokenBatch` still used for rendering | `core/src/domain/models.rs` | Dual model confusion |
| `to_legacy_batch()` conversion bridge | `core/src/domain/dtcg.rs:246` | Wasteful, deprecated |
| No inbound port trait | missing | Parsers aren't adapters |
| `render()` + `render_processed()` dual methods | `ports/renderer.rs` | Should be one method |

### Dependency Graph (Current)

```
artx-cli ──▶ artx-core (includes domain handlers)
         ──▶ parser ──▶ artx-core
         ──▶ generator ──▶ artx-core
         ──▶ renderer-css ──▶ artx-core
         ──▶ renderer-scss ──▶ artx-core
         ──▶ renderer-js ──▶ artx-core
         ──▶ renderer-json ──▶ artx-core
```

---

## Phase 1: Structural Rename — ✅ DONE

> **Completed.** All crate folders renamed, package names updated, imports migrated.
>
> Commits: `refactor: Phase 1 — rename crate folders, drop artx- prefix`

<details>
<summary>What was done (click to expand)</summary>

- Renamed 11 crate folders (artx-core→core, artx-cli→cli, etc.)
- Updated Cargo package names (artx-core kept to avoid Rust `core` conflict)
- Grouped renderers under `renderer/css|scss|js|json`
- Updated all `use` imports across 10 source files
- Updated workspace Cargo.toml
- All 93 tests pass, zero clippy warnings

</details>

---

## Phase 2: Merge Domains into Core — ✅ DONE

> **Completed.** Typography, colors, spacing handlers moved into core as submodules.
>
> Commits: `refactor: Phase 2 — merge domain handlers into core`

<details>
<summary>What was done (click to expand)</summary>

- Created `core/src/domain/{typography,colors,spacing}/` with handler.rs, models.rs, mod.rs
- Updated imports from `use artx_core::` to `use crate::` and `use super::models::`
- Deleted 3 standalone domain crates
- CLI imports from `artx_core::domain::typography::TypographyHandler` etc.
- Crate count: 11 → 8
- Core now has 62 tests (absorbed domain handler tests), total still 93

</details>

---

## Phase 3: Agnostic Token Model — ✅ DONE

> **Goal:** Rename and reorganize the token model so the core has zero knowledge of DTCG terminology. The current types in `dtcg.rs` are already mostly agnostic — they just need to be relocated and renamed.
>
> **Risk:** MEDIUM — touches the central data types used everywhere.
>
> **Status:** ✅ COMPLETE. Types relocated to `model/token.rs`, `model/resolved.rs`, `model/registry.rs`. `TokenRegistry` is the real struct with `resolve_aliases()`. `dtcg.rs` reduced to a backward-compat shim (re-exports + `to_legacy_batch()` only, removed in Phase 6). 93 tests pass.

### 3.1 What's Done ✅

- Created `core/src/model/` module (mod.rs, token.rs, resolved.rs, registry.rs)
- Added `pub type TokenRegistry = ResolvedTokenBatch` alias
- Added new API methods: `add()`, `tokens()`, `by_type()`, `by_prefix()`
- Updated all consumers (parser, generator, resolver, handlers) to import from `artx_core::model::*`
- `pub mod model` added to `core/src/lib.rs`
- All 93 tests pass

### 3.2 What's NOT Done ❌

1. **Types still live in `dtcg.rs`** — `model/token.rs`, `model/resolved.rs`, `model/registry.rs` are just `pub use` re-exports, not the actual type definitions
2. **`dtcg.rs` not deleted** — still 333 lines, should be emptied/removed after types move
3. **`TokenRegistry` is a type alias, not a standalone struct** — should be a real struct (rename `ResolvedTokenBatch` → `TokenRegistry` in-place)
4. **Resolver not integrated** — `resolve_batch()` is still a free function, not `TokenRegistry::resolve_aliases()`
5. **`to_legacy_batch()` still exists** in `dtcg.rs` (removal is Phase 6, but the function should at least move or stay clearly marked)

### 3.3 Remaining Steps (for next session)

1. Move all type definitions from `dtcg.rs` INTO `model/token.rs`, `model/resolved.rs`, `model/registry.rs`
2. Rename `ResolvedTokenBatch` struct to `TokenRegistry` (not just alias)
3. Delete `dtcg.rs` (or reduce to only `to_legacy_batch()` which stays until Phase 6)
4. Move `to_legacy_batch()` to `domain/models.rs` or a `compat.rs` module
5. Integrate resolver: add `resolve_aliases(&mut self)` method on `TokenRegistry`, keep `resolver.rs` as implementation detail
6. Run tests — all 93 must pass

### 3.4 Target TokenRegistry API

```rust
/// The central token collection — agnostic, resolved, ready for processing.
pub struct TokenRegistry {
    tokens: Vec<ResolvedToken>,
    metadata: HashMap<String, String>,
}

impl TokenRegistry {
    pub fn new() -> Self;
    pub fn add(&mut self, token: ResolvedToken);
    pub fn tokens(&self) -> &[ResolvedToken];
    pub fn by_type(&self, t: TokenType) -> Vec<&ResolvedToken>;
    pub fn by_prefix(&self, prefix: &str) -> Vec<&ResolvedToken>;
    pub fn resolve_aliases(&mut self) -> Result<()>;   // moved from resolver
    // Future: pub fn evaluate_expressions(&mut self) -> Result<()>;
}
```

### 3.5 Resolver Integration

Move `resolver.rs` logic INTO `TokenRegistry::resolve_aliases()`:

```rust
// BEFORE:
let batch = parse_file(&path)?;
let resolved = resolve_batch(batch)?;

// AFTER:
let mut registry = parse_file(&path)?;
registry.resolve_aliases()?;
```

Alternatively, keep resolver as a separate module but have it operate on `&mut TokenRegistry`.

---

## Phase 4: Inbound Port & Adapter Pattern — ✅ DONE

> **Goal:** Define a `TokenSource` trait (inbound port) in core. Parser and generator implement this trait as adapters.
>
> **Risk:** LOW — additive, wraps existing functions.
>
> **Status:** ✅ COMPLETE. `TokenSource` trait in `core/src/ports/source.rs`. `DtcgAdapter` (parser) and `ScaleGeneratorAdapter` (generator) both implement it. CLI uses `parse_file_with_source(&dyn TokenSource, path)`. 95 tests pass.

### 4.1 Inbound Port Trait

```rust
// core/src/ports/source.rs

/// Inbound port — any source of design tokens.
///
/// Implementations include:
/// - DTCG adapter (JSON/YAML files)
/// - Scale generator adapter (computed typography)
/// - Future: Figma adapter, Style Dictionary adapter
pub trait TokenSource: Send + Sync {
    /// Parse input and produce a token registry.
    fn parse(&self, input: &str) -> Result<TokenRegistry>;

    /// Human-readable source name (e.g., "dtcg-yaml", "scale-generator")
    fn name(&self) -> &'static str;

    /// Supported input formats (e.g., ["json", "yaml"])
    fn supported_formats(&self) -> Vec<&'static str>;
}
```

### 4.2 DTCG Adapter Implementation

```rust
// crates/parser/src/lib.rs

pub struct DtcgAdapter;

impl TokenSource for DtcgAdapter {
    fn parse(&self, input: &str) -> Result<TokenRegistry> {
        // Auto-detect JSON vs YAML and parse
        // (existing logic from json_parser.rs / yaml_parser.rs)
    }
    fn name(&self) -> &'static str { "dtcg" }
    fn supported_formats(&self) -> Vec<&'static str> { vec!["json", "yaml", "yml"] }
}
```

### 4.3 Generator Adapter Implementation

```rust
// crates/generator/src/lib.rs

pub struct ScaleGeneratorAdapter { pub config: ScaleConfig }

impl TokenSource for ScaleGeneratorAdapter {
    fn parse(&self, _input: &str) -> Result<TokenRegistry> {
        // Generate tokens from scale config
        // (existing logic from scale.rs / typography.rs)
    }
    fn name(&self) -> &'static str { "scale-generator" }
    fn supported_formats(&self) -> Vec<&'static str> { vec![] }
}
```

### 4.4 Rename Parser Crate

Optionally rename the `parser` crate to `adapter-dtcg` to make the hexagonal role explicit:

```
crates/parser/  →  crates/adapter/inbound/dtcg/
```

But this can also stay as `crates/parser/` for simplicity. The trait implementation is what matters, not the folder name. **Decision: keep `crates/parser/` for now, rename later if more inbound adapters arrive.**

### 4.5 Implementation Steps

1. Add `TokenSource` trait to `core/src/ports/source.rs`
2. Update `core/src/ports/mod.rs` to expose it
3. Implement `TokenSource` for `DtcgAdapter` in parser crate
4. Implement `TokenSource` for generator (optional — generator is special)
5. Update CLI to use `TokenSource` trait where appropriate
6. Run tests

---

## Phase 5: Clean Outbound Adapters — ✅ DONE

> **Goal:** Simplify `TokenRenderer` trait to a single render method that works with the new `TokenRegistry`/`ProcessedTokens`. Group renderer folders.
>
> **Risk:** MEDIUM — changes the renderer contract.
>
> **Status:** ✅ COMPLETE. `TokenRenderer` now has a single `render(&ProcessedTokens, ...)` method. CSS/SCSS/JS/JSON renderers migrated and CLI build path updated to pass `ProcessedTokens` in both handler and legacy branches. Output parity and full CLI test suite pass.

### 5.1 Simplified TokenRenderer Trait

```rust
// core/src/ports/renderer.rs

/// Outbound port — renders tokens to a specific format.
pub trait TokenRenderer: Send + Sync {
    /// Render processed tokens into a formatted string.
    fn render(
        &self,
        tokens: &ProcessedTokens,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String>;

    /// File extension (e.g., "css", "scss", "mjs", "json")
    fn extension(&self) -> &str;

    /// Output subdirectory name (e.g., "css", "scss", "js", "json")
    fn output_subdir(&self) -> &str;

    /// Human-readable name (e.g., "CSS Custom Properties")
    fn name(&self) -> &'static str;
}
```

**Key change:** Remove the dual `render()` + `render_processed()` methods. There is only ONE render method that takes `ProcessedTokens`.

### 5.2 ProcessedTokens Enhancement

The current `ProcessedTokens` stores `tokens: serde_json::Value` which is too loose. After the legacy bridge is removed, this should carry typed data:

```rust
pub struct ProcessedTokens {
    pub domain: String,
    pub registry: TokenRegistry,    // was: tokens: serde_json::Value
    pub metadata: HashMap<String, String>,
}
```

This change happens in Phase 6 after the legacy bridge is removed.

### 5.3 Renderer Folder Structure

```
crates/renderer/
├── css/
│   ├── Cargo.toml    (name = "renderer-css")
│   └── src/lib.rs
├── scss/
│   ├── Cargo.toml    (name = "renderer-scss")
│   └── src/lib.rs
├── js/
│   ├── Cargo.toml    (name = "renderer-js")
│   └── src/lib.rs
└── json/
    ├── Cargo.toml    (name = "renderer-json")
    └── src/lib.rs
```

### 5.4 Implementation Steps

1. Update `TokenRenderer` trait (remove `render()` legacy method)
2. Update all 4 renderer crates to implement the new single-method trait
3. Each renderer must deserialize `ProcessedTokens.tokens` (JSON) into its needed format
4. Update CLI `output.rs` to use new trait signature
5. Run output parity tests to verify no regressions
6. Run all tests

---

## Phase 5.5: Outbound Adapter Taxonomy — ✅ DONE

> **Goal:** Formalize renderer as one outbound adapter subtype and prepare extension points for non-rendering outbound adapters (API, persistence, sync, reporting) without breaking current CLI flow.
>
> **Risk:** LOW — naming/contract clarification and additive interfaces only.
>
> **Status:** ✅ COMPLETE. Core ports now classify inbound vs outbound adapters explicitly. `TokenRenderer` is documented as the rendering outbound subtype, and additive outbound port stubs were introduced for `TokenSink`, `TokenPublish`, and `TokenReport` (not yet wired).

### 5.5.1 Scope

1. Keep `TokenRenderer` as the renderer-specific outbound port.
2. Introduce terminology in code/docs: "outbound adapters" (category) vs "renderers" (subtype).
3. Define candidate outbound ports for future implementation (do not wire yet):
   - `TokenSink` (persist/store processed tokens)
   - `TokenPublish` (push/sync to remote systems)
   - `TokenReport` (emit validation/report artifacts)
4. Ensure no behavior change in existing renderer pipeline.

### 5.5.2 Deliverables

- Architecture docs updated with adapter taxonomy.
- Core port docs updated to classify `TokenRenderer` under outbound adapters.
- Optional stub trait file(s) for future outbound ports, gated as unused until first adapter is implemented.
- No output format regressions (CSS/SCSS/JS/JSON parity preserved).

### 5.5.3 Exit Criteria

- Team can describe architecture as:
  - inbound adapters (`TokenSource`)
  - outbound adapters (renderers now, additional outbound adapters later)
- Renderer naming remains stable in code while outbound terminology is consistent in docs.

---

## Phase 6: Remove Legacy Bridge — ✅ DONE

> **Goal:** Delete `models.rs` (legacy `TokenBatch`, `Token`, `TokenScope`) and `to_legacy_batch()`. All rendering goes through `ProcessedTokens` directly.
>
> **Risk:** HIGH — this is the biggest breaking internal change. But the test suite covers this.
>
> **Prerequisite:** Phase 5 must be complete (renderers use new trait).
>
> **Status:** ✅ COMPLETE. `core/src/domain/models.rs` removed, `to_legacy_batch()` removed from `dtcg.rs`, renderer adapters now deserialize `TokenRegistry` and project to renderer tokens via `model/render.rs`, and build no longer uses deprecated bridge conversions.

### 6.1 What Gets Deleted

- `core/src/domain/models.rs` — entire file
- `core/src/domain/dtcg.rs::to_legacy_batch()` — function
- All `#[allow(deprecated)]` annotations referencing legacy batch
- The `render()` method from old `TokenRenderer` trait

### 6.2 Renderer Rewrite

Each renderer must be updated to work directly with `ProcessedTokens` containing a `TokenRegistry`:

**CSS Renderer example:**
```rust
impl TokenRenderer for CssRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        // Work directly with tokens.registry
        let static_tokens = tokens.registry.tokens()
            .filter(|t| t.scope.is_none());
        let responsive_tokens = tokens.registry.tokens()
            .filter(|t| t.scope.is_some());
        // ... generate CSS custom properties
    }
}
```

### 6.3 Build Command Simplification

```rust
// BEFORE (build.rs):
let batch = to_legacy_batch(&resolved);           // wasteful conversion
let renderer = select_renderer(&format);
let output = renderer.render(&batch, &naming, &context)?;

// AFTER:
let processed = handler.process(registry, &naming)?;
let renderer = select_renderer(&format);
let output = renderer.render(&processed, &naming, &context)?;
```

### 6.4 Implementation Steps

1. Ensure all renderers implement the new `render()` with `ProcessedTokens`
2. Update build.rs to use handler → render pipeline exclusively (no legacy fallback)
3. Delete `models.rs`
4. Delete `to_legacy_batch()` from wherever it now lives (model/ or dtcg.rs)
5. Remove all `#[allow(deprecated)]` annotations
6. Run ALL tests — output parity tests are critical here
7. Test full end-to-end: `artx build` must produce identical output

---

## Phase 6.1: Typed ProcessedTokens Hardening — ✅ DONE

> **Goal:** Remove the remaining loose JSON bridge inside `ProcessedTokens` by replacing `tokens: serde_json::Value` with `registry: TokenRegistry` end-to-end.
>
> **Risk:** MEDIUM — touches handler output + all renderer adapters, but behavior should remain unchanged.
>
> **Status:** ✅ COMPLETE. `ProcessedTokens` now carries `registry: TokenRegistry` (no `serde_json::Value` field). Renderers consume `tokens.registry` directly, handlers and CLI now construct typed `ProcessedTokens`, and test suite remains green with output parity.

### 6.1.1 Why this phase exists

Phase 6 removed legacy `TokenBatch` conversion, but `ProcessedTokens` still stores `serde_json::Value`, and renderers deserialize back into `TokenRegistry`. This creates avoidable conversion overhead and weakens type safety.

### 6.1.2 Target changes

1. Update `ProcessedTokens`:
   - from: `tokens: serde_json::Value`
   - to: `registry: TokenRegistry`
2. Update all domain handlers to return typed `ProcessedTokens`.
3. Update all renderers to consume `tokens.registry` directly (remove `serde_json::from_value(...)` in renderers).
4. Update CLI build path to construct `ProcessedTokens` with typed registry only.
5. Keep output parity unchanged (CSS/SCSS/JS/JSON).

### 6.1.3 Exit criteria

- No `serde_json::Value` field in `ProcessedTokens`.
- No renderer deserialization from `ProcessedTokens.tokens`.
- Full test suite and output parity tests pass with identical generated output.

---

## Phase 7: DTCG JSON Schema Input — ✅ DONE

> **Goal:** Ensure proper DTCG-spec JSON input support alongside YAML.
>
> **Risk:** LOW — parser already handles JSON, just needs verification and possible enhancement.
>
> **Status:** ✅ COMPLETE. Added DTCG fixtures under `crates/parser/tests/fixtures/dtcg` (`colors`, `spacing`, `typography` in YAML+JSON, plus `references.json`) and parity tests in `crates/parser/tests/json_yaml_parity.rs` to assert JSON/YAML parse equivalence. Schema validation remains optional and can be added later.

### 7.1 Current State

The parser already supports both JSON and YAML via `parse_file()` auto-detection. However:
- The JSON parser may not handle all DTCG spec edge cases
- No JSON Schema validation against the official DTCG schema
- No explicit DTCG JSON format adapter (it's the same code path)

### 7.2 Tasks

1. **Verify JSON input** with full DTCG-spec JSON files (all token types)
2. **Add test fixtures** — JSON equivalents of all existing YAML token files
3. **JSON Schema validation** (optional) — validate input against DTCG JSON Schema before parsing
4. **Ensure parity** — same YAML and JSON input must produce identical `TokenRegistry`

### 7.3 Test Fixtures to Create

```
tests/fixtures/
├── dtcg/
│   ├── colors.json           (equivalent of tokens/colors.yaml)
│   ├── colors.yaml
│   ├── spacing.json
│   ├── spacing.yaml
│   ├── typography.json
│   ├── typography.yaml
│   └── references.json       (alias resolution test)
```

### 7.4 Parity Test

```rust
#[test]
fn json_yaml_parity() {
    let json_batch = parse_file("fixtures/colors.json")?;
    let yaml_batch = parse_file("fixtures/colors.yaml")?;
    assert_eq!(json_batch.tokens.len(), yaml_batch.tokens.len());
    // Compare token paths, types, and values
}
```

---

## Phase 8: Value Expression AST (Future-Ready) — ✅ DONE

> **Goal:** Prepare the token model for complex value expressions like `calc({spacing.base} * 1.5)` or fluid typography formulas.
>
> **Risk:** LOW — additive, no breaking changes. This is forward-looking infrastructure.
>
> **When:** After Phases 1-7 are complete. Not urgent.
>
> **Status:** ✅ COMPLETE. Added `ValueExpression`/`MathOp` model types in core, added parser-side `expression_parser` using `nom`, added `TokenRegistry::evaluate_expressions()` pipeline entrypoint, and wired CLI flows (`build`/`convert`/`validate`) to call the evaluation stage after alias resolution. Added expression parser tests.

### 8.1 When Do You Need an AST?

| Scenario | AST Needed? |
|----------|-------------|
| Simple values: `"1.5rem"`, `"#ff0000"` | No |
| Simple references: `"{colors.primary}"` | No (current resolver handles this) |
| Math expressions: `"{spacing.base} * 1.5"` | **Yes** |
| Calc functions: `"calc({spacing.md} + {spacing.sm})"` | **Yes** |
| Fluid typography: `"clamp({type.min}, {type.preferred}, {type.max})"` | **Yes** |
| Conditional values: `"if(dark-mode, #000, #fff)"` | **Yes** |

### 8.2 Value Expression Model

```rust
/// A token value that may contain expressions.
pub enum ValueExpression {
    /// Literal value — no computation needed
    Literal(TokenValue),

    /// Reference to another token
    Reference(String),  // e.g., "{colors.primary}"

    /// Binary operation
    BinaryOp {
        left: Box<ValueExpression>,
        op: MathOp,
        right: Box<ValueExpression>,
    },

    /// Function call
    Function {
        name: String,           // e.g., "calc", "clamp", "rgba"
        args: Vec<ValueExpression>,
    },
}

pub enum MathOp { Add, Sub, Mul, Div }
```

### 8.3 Expression Parser

Use the `nom` crate for parsing value strings into the AST:

```rust
// In parser crate
fn parse_value_expression(input: &str) -> Result<ValueExpression> {
    if is_simple_value(input) {
        return Ok(ValueExpression::Literal(...));
    }
    if is_reference(input) {
        return Ok(ValueExpression::Reference(...));
    }
    // Parse complex expressions with nom
    nom_parser::parse(input)
}
```

### 8.4 Evaluation

```rust
impl TokenRegistry {
    pub fn evaluate_expressions(&mut self) -> Result<()> {
        // Walk all tokens, evaluate ValueExpression → TokenValue
        // Requires resolved references first
    }
}
```

### 8.5 Implementation Steps (when ready)

1. Add `nom` dependency to parser crate
2. Define `ValueExpression` enum in `core/src/model/`
3. Create expression parser in parser crate
4. Add `evaluate_expressions()` to `TokenRegistry`
5. Update pipeline: parse → resolve → **evaluate** → process → render
6. Add test cases for math expressions

---

## Phase 8.1: Expression Evaluation Engine — ✅ DONE

> **Goal:** Implement real expression evaluation semantics for the Phase 8 AST so expression tokens produce computed values (not just parsed structures).
>
> **Risk:** MEDIUM — changes token value semantics and must preserve existing outputs for non-expression tokens.
>
> **Status:** ✅ COMPLETE. Implemented `core/src/model/expression_eval.rs` with real evaluation for `Literal`, `Reference`, `BinaryOp`, and `Function` (`calc`, `clamp`) plus strict erroring for unsupported operations/functions. `TokenRegistry::evaluate_expressions()` now mutates registry values, and the full CLI/test pipeline remains green.

### 8.1.1 Scope

1. Implement `TokenRegistry::evaluate_expressions()` (currently no-op).
2. Evaluate supported AST nodes into `TokenValue`:
   - `Literal`
   - `Reference` (already resolved aliases should still be respected)
   - `BinaryOp` (`+`, `-`, `*`, `/`) for numeric/dimension-safe combinations
   - `Function` for initial set: `calc(...)`, `clamp(...)` (others return explicit error for now)
3. Enforce type-safe operations:
   - number + number ✅
   - dimension +/- dimension with same unit ✅
   - number * dimension / dimension * number ✅
   - invalid unit/type mixes ❌ with clear error
4. Keep evaluation deterministic and side-effect free.

### 8.1.2 Implementation Plan

1. Add evaluator module:
   - `core/src/model/expression_eval.rs`
   - `pub fn evaluate_expression(expr: &ValueExpression, registry: &TokenRegistry) -> Result<TokenValue>`
2. Wire `TokenRegistry::evaluate_expressions()` to:
   - detect expression-like token values,
   - parse (or consume pre-parsed AST),
   - replace token value with evaluated `TokenValue`,
   - preserve token metadata.
3. Keep pipeline order:
   - `parse -> resolve_aliases -> evaluate_expressions -> process -> render`
4. Add strict error propagation (no silent fallback to raw string on invalid expressions).

### 8.1.3 Test Requirements

Add/extend tests in parser/core to cover:

- `{spacing.base} * 1.5` resolves to expected dimension.
- `calc({spacing.md} + {spacing.sm})` resolves correctly.
- `clamp({type.min}, {type.pref}, {type.max})` returns stable output type.
- Invalid operations fail with actionable errors:
  - mixed units (`rem + px`)
  - divide by zero
  - unknown function name
  - malformed expression.
- Non-expression tokens remain unchanged (parity safety).

### 8.1.4 Exit Criteria

- `evaluate_expressions()` performs real evaluation and mutates registry values.
- CLI `build`, `convert`, and `validate` continue passing with existing fixtures.
- New expression evaluation tests pass.
- Existing output parity tests still pass.

---

## Phase 8.2: Parser/Evaluator Unification

> **Goal:** Remove duplicate expression parsing logic and establish one canonical parser path for evaluation and validation.
>
> **Risk:** MEDIUM — behavior drift risk if parser semantics diverge during refactor.
>
> **Status:** COMPLETE ✅

### 8.2.1 Why this phase exists

Phase 8.1 introduced working evaluation semantics, but parsing now exists in two places:

- `parser/src/expression_parser.rs` (nom-based parser)
- `core/src/model/expression_eval.rs` (custom lexer/parser)

This duplication increases maintenance cost and can introduce subtle inconsistencies.

### 8.2.2 Scope

1. Choose one canonical parser implementation (recommended: nom-based parser).
2. Remove duplicated parser path from the non-canonical location.
3. Ensure `evaluate_expressions()` and validation use the same parser behavior.
4. Preserve all current expression semantics:
   - operator precedence and grouping
   - unary minus
   - references
   - `calc(...)`, `clamp(...)`
5. Keep current error strictness (malformed expressions fail explicitly).

### 8.2.3 Implementation steps

1. Expose a stable parser API returning `ValueExpression`.
2. Refactor core evaluator to consume that API instead of private duplicate parsing.
3. Delete duplicated lexer/parser code.
4. Keep integration points unchanged:
   - `build`, `convert`, `validate` still call `evaluate_expressions()` after alias resolution.
5. Run full regression suite.

### 8.2.4 Test requirements

- Add parser conformance tests (precedence, unary, nested functions, malformed tails).
- Re-run all existing Phase 8.1 expression evaluation tests unchanged.
- Add equivalence tests to prove canonical parser output/evaluation parity for known fixtures.
- Confirm non-expression output parity remains unchanged.

### 8.2.5 Exit criteria

- Exactly one expression parser implementation remains in the codebase.
- `evaluate_expressions()` uses canonical parser path.
- Full tests/build pass with no behavior regressions.

---

## Dependency Graph

### Target (after all phases)

```
                      ┌──────────┐
                      │   cli    │
                      └──┬───┬──┘
                         │   │
           ┌─────────────┤   ├─────────────┐
           ▼             ▼   ▼             ▼
    ┌──────────┐  ┌───────────────┐  ┌───────────┐
    │  parser  │  │  artx-core    │  │ generator │
    │          │  │               │  │           │
    │ (inbound │  │  model/       │  │ (inbound  │
    │  adapter)│  │  ports/       │  │  adapter) │
    └────┬─────┘  │  domain/     │  └─────┬─────┘
         │        │    typography │        │
         │        │    colors    │        │
         │        │    spacing   │        │
         ▼        │  resolver/   │        ▼
    depends on    │  naming/     │   depends on
    artx-core     └──────┬───────┘   artx-core
                         │
              ┌──────────┼──────────┐
              ▼          ▼          ▼
        ┌──────────┐ ┌──────┐ ┌────────┐
        │renderer- │ │rend- │ │renderer│
        │css       │ │scss  │ │-js/json│
        └──────────┘ └──────┘ └────────┘
        all depend on artx-core
```

**Crate count: 8** (down from 11)

---

## File-by-File Migration Map

### Phase 1 Renames — ✅ DONE

### Phase 2 Merges — ✅ DONE

### Phase 3 Model Reorg

| Source | Destination |
|--------|-------------|
| `core/src/domain/dtcg.rs` (Token types) | `core/src/model/token.rs` |
| `core/src/domain/dtcg.rs` (ResolvedToken) | `core/src/model/resolved.rs` |
| `core/src/domain/dtcg.rs` (ResolvedTokenBatch) | `core/src/model/registry.rs` (→ TokenRegistry) |
| `core/src/domain/dtcg.rs` (to_legacy_batch) | **DELETE** (Phase 6) |
| `core/src/domain/models.rs` | **DELETE** (Phase 6) |

---

## Test Strategy

### Baseline

Before any refactoring begins, establish the baseline:

```sh
cargo test --all 2>&1 | grep "test result" | tee test-baseline.txt
# Expected: 93 tests, 0 failures
```

### Per-Phase Verification

After each phase:

1. `cargo test --all` — all existing tests pass
2. `cargo build --release` — binary compiles
3. `cargo clippy --all` — no new warnings
4. Manual smoke test: `./target/release/artx build` on example project

### Output Parity Tests

The existing `crates/cli/tests/output_parity.rs` tests are CRITICAL. They verify that CSS/SCSS/JS/JSON output hasn't changed. These must pass throughout all phases.

### New Tests to Add

| Phase | Test |
|-------|------|
| Phase 2 | Domain handlers accessible from core: `artx_core::domain::typography::TypographyHandler` |
| Phase 3 | `TokenRegistry` API tests (add, by_type, by_prefix, resolve_aliases) |
| Phase 4 | `TokenSource` trait implemented by parser |
| Phase 7 | JSON/YAML parity tests for all token types |
| Phase 8 | Expression parsing and evaluation tests |

---

## Future Roadmap

These are NOT part of this refactoring but inform the architecture decisions:

| Feature | Architecture Impact |
|---------|-------------------|
| **GUI application** | CLI becomes one shell; core stays the same. Add a GUI shell crate alongside CLI. |
| **Figma adapter** | New inbound adapter implementing `TokenSource`. No core changes. |
| **Tailwind output** | New outbound adapter implementing `TokenRenderer`. No core changes. |
| **Swift UI output** | Same — new renderer adapter. |
| **Plugin system** | Dynamic loading of `TokenSource` / `TokenRenderer` implementations (dylib or WASI). |
| **Style Dictionary compat** | New inbound adapter parsing Style Dictionary JSON format. |
| **Theming / dark mode** | New domain handler in core. |
| **Shadows / borders** | New domain handlers in core (types already in TokenValue enum). |
| **Package rename** | `artx-cli` npm package → `@raynd/artx` or `@raynd/artx-engine`. The Rust binary name `artx` stays. |

---

## Execution Order Summary

```
Phase 1  ──▶  Phase 2  ──▶  Phase 3  ──▶  Phase 4  ──▶  Phase 5  ──▶  Phase 5.5  ──▶  Phase 6  ──▶  Phase 6.1  ──▶  Phase 7  ──▶  Phase 8  ──▶  Phase 8.1  ──▶  Phase 8.2
Rename       Merge         Agnostic      Inbound       Clean         Adapter         Remove       Typed            JSON          AST            Evaluate         Unify
folders      domains       model         port          outbound      taxonomy        legacy       hardening        schema        scaffold       expressions      parsers
             into core                   trait         adapters      (interim)       bridge       (`ProcessedTokens`) input

  ✅ DONE      ✅ DONE     ✅ DONE      ✅ DONE       ✅ DONE        ✅ DONE         ✅ DONE      ✅ DONE           ✅ DONE       ✅ DONE         ✅ DONE          ✅ DONE
```

> **Phases 1–8.2 complete.** Next follow-up: post-refactor onboarding/integration initiative.

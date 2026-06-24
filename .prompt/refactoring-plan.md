# Artx v1.0 Architecture Refactoring Plan

> **Goal:** Transform Artx from a flat collection of `artx-*` crates into a clean Hexagonal Architecture (Ports & Adapters) with an agnostic token model at its core — scalable, extensible, and future-proof for GUI and plugin support.
>
> **Constraint:** Current functionality (93 tests, all output formats, full install pipeline) must never break.

---

## Table of Contents

1. [Architecture Vision](#1-architecture-vision)
2. [Current State Analysis](#2-current-state-analysis)
3. [Phase 1: Structural Rename](#phase-1-structural-rename)
4. [Phase 2: Merge Domains into Core](#phase-2-merge-domains-into-core)
5. [Phase 3: Agnostic Token Model](#phase-3-agnostic-token-model)
6. [Phase 4: Inbound Port & Adapter Pattern](#phase-4-inbound-port--adapter-pattern)
7. [Phase 5: Clean Outbound Adapters](#phase-5-clean-outbound-adapters)
8. [Phase 6: Remove Legacy Bridge](#phase-6-remove-legacy-bridge)
9. [Phase 7: DTCG JSON Schema Input](#phase-7-dtcg-json-schema-input)
10. [Phase 8: Value Expression AST](#phase-8-value-expression-ast)
11. [Dependency Graph](#dependency-graph)
12. [File-by-File Migration Map](#file-by-file-migration-map)
13. [Test Strategy](#test-strategy)
14. [Future Roadmap](#future-roadmap)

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

---

## 2. Current State Analysis

### What's Good ✅

- `DomainHandler` trait is well-designed (process + validate)
- `TokenRenderer` trait with render context works
- DTCG types in `dtcg.rs` are mostly format-agnostic already (Token, TokenValue, TokenType)
- Resolver handles aliases and circular detection correctly
- Naming system is clean and extensible
- Parser already supports both JSON and YAML

### What Needs Fixing ❌

| Problem | Location | Impact |
|---------|----------|--------|
| `artx-` prefix on all crate names/folders | everywhere | Cluttered, redundant |
| Flat crate structure | `crates/` | No logical grouping |
| DTCG types live in core as `dtcg.rs` | `core/src/domain/dtcg.rs` | Core knows about DTCG naming |
| Legacy `Token`/`TokenBatch` still used for rendering | `core/src/domain/models.rs` | Dual model confusion |
| `to_legacy_batch()` conversion bridge | `core/src/domain/dtcg.rs:246` | Wasteful, deprecated |
| No inbound port trait | missing | Parsers aren't adapters |
| `render()` + `render_processed()` dual methods | `ports/renderer.rs` | Should be one method |
| Domain handlers are separate crates | 3 crates | Should be modules in core |
| 11 separate crates for a small project | workspace | Over-decomposed |

### Dependency Graph (Current)

```
artx-cli ──▶ artx-core
         ──▶ artx-parser ──▶ artx-core
         ──▶ artx-generate ──▶ artx-core
         ──▶ artx-domain-typography ──▶ artx-core
         ──▶ artx-domain-colors ──▶ artx-core
         ──▶ artx-domain-spacing ──▶ artx-core
         ──▶ artx-render-css ──▶ artx-core
         ──▶ artx-render-scss ──▶ artx-core
         ──▶ artx-render-js ──▶ artx-core
         ──▶ artx-render-json ──▶ artx-core
```

---

## Phase 1: Structural Rename

> **Goal:** Remove `artx-` prefix from all crate names and folders. Group related crates under `adapter/`, `domain/` inside core.
>
> **Risk:** LOW — pure mechanical rename, no logic changes.
>
> **Tests after:** All 93 must pass.

### 1.1 Folder Renames

```
BEFORE                              AFTER
crates/artx-core/            →     crates/core/
crates/artx-cli/             →     crates/cli/
crates/artx-parser/          →     crates/parser/
crates/artx-generate/        →     crates/generator/
crates/artx-render-css/      →     crates/renderer/css/
crates/artx-render-scss/     →     crates/renderer/scss/
crates/artx-render-js/       →     crates/renderer/js/
crates/artx-render-json/     →     crates/renderer/json/
crates/artx-domain-typography/ →   (merged into core — see Phase 2)
crates/artx-domain-colors/    →   (merged into core — see Phase 2)
crates/artx-domain-spacing/   →   (merged into core — see Phase 2)
```

### 1.2 Cargo Package Names

In each crate's `Cargo.toml`, update `[package] name`:

| Old name | New name | Rust import |
|----------|----------|-------------|
| `artx-core` | `artx-core` | `use artx_core::` |
| `artx-cli` | `artx-cli` | `use artx_cli::` (binary crate) |
| `artx-parser` | `parser` | `use parser::` |
| `artx-generate` | `generator` | `use generator::` |
| `artx-render-css` | `renderer-css` | `use renderer_css::` |
| `artx-render-scss` | `renderer-scss` | `use renderer_scss::` |
| `artx-render-js` | `renderer-js` | `use renderer_js::` |
| `artx-render-json` | `renderer-json` | `use renderer_json::` |

> **Note:** `artx-core` keeps the `artx-` prefix because `core` is a Rust built-in crate name. Using `core` would shadow `::core` and cause subtle compilation issues. The folder is still renamed to `core/` for cleanliness.

### 1.3 Workspace Cargo.toml Update

```toml
[workspace]
resolver = "2"
members = [
    "crates/core",
    "crates/cli",
    "crates/parser",
    "crates/generator",
    "crates/renderer/css",
    "crates/renderer/scss",
    "crates/renderer/js",
    "crates/renderer/json",
]
```

### 1.4 Import Updates

Every `.rs` file that uses `use artx_parser::` must change to `use parser::`. Search-and-replace list:

```
artx_parser     →  parser
artx_generate   →  generator
artx_render_css →  renderer_css
artx_render_scss → renderer_scss
artx_render_js  →  renderer_js
artx_render_json → renderer_json
artx_domain_typography → artx_core::domain::typography  (after Phase 2)
artx_domain_colors     → artx_core::domain::colors      (after Phase 2)
artx_domain_spacing    → artx_core::domain::spacing      (after Phase 2)
```

### 1.5 Implementation Steps

1. Create target folder structure (`crates/renderer/css/`, etc.)
2. Move files with `git mv` to preserve history
3. Update all `Cargo.toml` files (package names + dependency paths)
4. Update root workspace `Cargo.toml`
5. Global search-replace imports in all `.rs` files
6. Update `.github/workflows/release.yml` if it references crate paths
7. Run `cargo test --all` — all 93 tests must pass
8. Run `cargo build --release` — binary must compile
9. Run `cargo clippy --all` — no new warnings

---

## Phase 2: Merge Domains into Core

> **Goal:** Move typography, colors, and spacing handlers from standalone crates into `core/src/domain/` modules.
>
> **Rationale:** Domain handlers are pure business logic — they operate on the agnostic model with no I/O. They belong in the core hexagon. Having them as separate crates was over-decomposition that adds dependency complexity without benefit.
>
> **Risk:** LOW — moving code, no logic changes.

### 2.1 Target Structure (core crate)

```
crates/core/src/
├── lib.rs
├── domain/
│   ├── mod.rs
│   ├── handler.rs          (DomainHandler trait, ProcessedTokens, DomainRegistry)
│   ├── registry.rs         (handler initialization helpers)
│   ├── typography/
│   │   ├── mod.rs
│   │   ├── handler.rs      (TypographyHandler)
│   │   └── models.rs       (TypographyToken, TypographyMetadata, etc.)
│   ├── colors/
│   │   ├── mod.rs
│   │   ├── handler.rs      (ColorsHandler)
│   │   └── models.rs       (ColorToken, ColorFormat, etc.)
│   └── spacing/
│       ├── mod.rs
│       ├── handler.rs      (SpacingHandler)
│       └── models.rs       (SpacingToken, SpacingUnit, etc.)
├── model/                  (Phase 3 — agnostic token model)
├── ports/
│   ├── mod.rs
│   ├── source.rs           (Phase 4 — TokenSource trait)
│   └── renderer.rs         (TokenRenderer trait)
└── ...
```

### 2.2 Implementation Steps

1. Create `core/src/domain/typography/`, `colors/`, `spacing/` directories
2. Copy handler.rs and models.rs from each domain crate into core
3. Update imports (replace `use artx_core::` with `use crate::`)
4. Update `core/src/domain/mod.rs` to expose new modules
5. Delete standalone domain crates
6. Update CLI's `handlers.rs` imports: `use artx_core::domain::typography::TypographyHandler`
7. Remove domain crates from workspace Cargo.toml
8. Remove domain crate dependencies from `cli/Cargo.toml`
9. Run tests

### 2.3 API Change

The `DomainRegistry` initialization moves from CLI to core:

```rust
// BEFORE (in cli/src/handlers.rs):
use artx_domain_typography::TypographyHandler;
use artx_domain_colors::ColorsHandler;
use artx_domain_spacing::SpacingHandler;

pub fn initialize_handlers() -> DomainRegistry { ... }

// AFTER (in core/src/domain/registry.rs):
use crate::domain::typography::TypographyHandler;
use crate::domain::colors::ColorsHandler;
use crate::domain::spacing::SpacingHandler;

pub fn create_default_registry() -> DomainRegistry { ... }
```

The CLI's `handlers.rs` becomes a thin wrapper or is eliminated entirely.

---

## Phase 3: Agnostic Token Model

> **Goal:** Rename and reorganize the token model so the core has zero knowledge of DTCG terminology. The current types in `dtcg.rs` are already mostly agnostic — they just need to be relocated and renamed.
>
> **Risk:** MEDIUM — touches the central data types used everywhere.

### 3.1 The Current Situation

`core/src/domain/dtcg.rs` contains:
- `Token` (path, token_type, value, description, extensions)
- `TokenValue` enum (Color, Dimension, FontFamily, etc.)
- `TokenType` enum
- `ResolvedToken` (path, name, token_type, value, scope, description)
- `ResolvedTokenBatch` (tokens vec + metadata)
- `to_legacy_batch()` — deprecated bridge

Despite the filename `dtcg.rs`, these types are **already format-agnostic**. The `Token` struct doesn't reference DTCG at all. It's just poorly named/placed.

### 3.2 Target Model

Create `core/src/model/` directory:

```
core/src/model/
├── mod.rs          (re-exports)
├── token.rs        (Token, TokenValue, TokenType)
├── registry.rs     (TokenRegistry — renamed from ResolvedTokenBatch)
└── resolved.rs     (ResolvedToken — intermediate form)
```

### 3.3 Type Renames

| Current | New | Rationale |
|---------|-----|-----------|
| `ResolvedTokenBatch` | `TokenRegistry` | "Registry" better conveys a collection of resolved tokens ready for processing |
| `ResolvedToken` | `ResolvedToken` | Keep — name is already good |
| `Token` (in dtcg.rs) | `Token` | Keep — move to `model/token.rs` |
| `TokenValue` | `TokenValue` | Keep — already agnostic |
| `TokenType` | `TokenType` | Keep — already agnostic |
| `TokenBatch` (in models.rs) | **DELETE** | Legacy, replaced by TokenRegistry |
| `Token` (in models.rs) | **DELETE** | Legacy, replaced by model::Token |
| `to_legacy_batch()` | **DELETE** | Bridge no longer needed after Phase 6 |

### 3.4 TokenRegistry API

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

### 3.5 Implementation Steps

1. Create `core/src/model/` with token.rs, registry.rs, resolved.rs
2. Move types from `dtcg.rs` into new modules
3. Rename `ResolvedTokenBatch` → `TokenRegistry` everywhere
4. Update `domain/mod.rs` to expose `model` module
5. Delete `dtcg.rs` (contents moved)
6. Update all `use` statements across all crates (parser, generator, renderers, CLI)
7. Keep `models.rs` temporarily (removed in Phase 6)
8. Run tests — all must pass

### 3.6 Resolver Integration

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

## Phase 4: Inbound Port & Adapter Pattern

> **Goal:** Define a `TokenSource` trait (inbound port) in core. Parser and generator implement this trait as adapters.
>
> **Risk:** LOW — additive, wraps existing functions.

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

## Phase 5: Clean Outbound Adapters

> **Goal:** Simplify `TokenRenderer` trait to a single render method that works with the new `TokenRegistry`/`ProcessedTokens`. Group renderer folders.
>
> **Risk:** MEDIUM — changes the renderer contract.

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

## Phase 6: Remove Legacy Bridge

> **Goal:** Delete `models.rs` (legacy `TokenBatch`, `Token`, `TokenScope`) and `to_legacy_batch()`. All rendering goes through `ProcessedTokens` directly.
>
> **Risk:** HIGH — this is the biggest breaking internal change. But the test suite covers this.
>
> **Prerequisite:** Phase 5 must be complete (renderers use new trait).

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

## Phase 7: DTCG JSON Schema Input

> **Goal:** Ensure proper DTCG-spec JSON input support alongside YAML.
>
> **Risk:** LOW — parser already handles JSON, just needs verification and possible enhancement.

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

## Phase 8: Value Expression AST (Future-Ready)

> **Goal:** Prepare the token model for complex value expressions like `calc({spacing.base} * 1.5)` or fluid typography formulas.
>
> **Risk:** LOW — additive, no breaking changes. This is forward-looking infrastructure.
>
> **When:** After Phases 1-7 are complete. Not urgent.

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

### Phase 1 Renames

| Source | Destination |
|--------|-------------|
| `crates/artx-core/` | `crates/core/` |
| `crates/artx-cli/` | `crates/cli/` |
| `crates/artx-parser/` | `crates/parser/` |
| `crates/artx-generate/` | `crates/generator/` |
| `crates/artx-render-css/` | `crates/renderer/css/` |
| `crates/artx-render-scss/` | `crates/renderer/scss/` |
| `crates/artx-render-js/` | `crates/renderer/js/` |
| `crates/artx-render-json/` | `crates/renderer/json/` |

### Phase 2 Merges

| Source | Destination |
|--------|-------------|
| `crates/artx-domain-typography/src/handler.rs` | `crates/core/src/domain/typography/handler.rs` |
| `crates/artx-domain-typography/src/models.rs` | `crates/core/src/domain/typography/models.rs` |
| `crates/artx-domain-colors/src/handler.rs` | `crates/core/src/domain/colors/handler.rs` |
| `crates/artx-domain-colors/src/models.rs` | `crates/core/src/domain/colors/models.rs` |
| `crates/artx-domain-spacing/src/handler.rs` | `crates/core/src/domain/spacing/handler.rs` |
| `crates/artx-domain-spacing/src/models.rs` | `crates/core/src/domain/spacing/models.rs` |
| `crates/artx-domain-typography/` | **DELETE** |
| `crates/artx-domain-colors/` | **DELETE** |
| `crates/artx-domain-spacing/` | **DELETE** |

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

The existing `crates/artx-cli/tests/output_parity.rs` tests are CRITICAL. They verify that CSS/SCSS/JS/JSON output hasn't changed. These must pass throughout all phases.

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
Phase 1  ──▶  Phase 2  ──▶  Phase 3  ──▶  Phase 4  ──▶  Phase 5  ──▶  Phase 6  ──▶  Phase 7  ──▶  Phase 8
Rename       Merge         Agnostic      Inbound       Clean         Remove       JSON          AST
folders      domains       model         port          outbound      legacy       schema        (future)
             into core                   trait         adapters      bridge       input

LOW risk     LOW risk      MEDIUM risk   LOW risk      MEDIUM risk   HIGH risk    LOW risk      LOW risk
```

> Each phase is independently deployable. Tests must pass after every phase. No phase depends on a later phase.

# Architecture — Artx (Current State — FINAL)

> **Purpose:** Reference of the current hexagonal architecture, crates, ports, and data flow.
> **Status:** ✅ Production ready (DTCG-first, all legacy code removed)
> **Last updated:** 2026-06-22

---

## Hexagonal Architecture

```
┌─────────────────┐     ┌───────────────────┐     ┌──────────────────┐
│  Source Adapter │────▶│      Domain       │────▶│ Renderer Adapter │
│  (YAML/JSON)    │     │  (Pure Logic)     │     │ (CSS/SCSS/JS)    │
└─────────────────┘     └───────────────────┘     └──────────────────┘
```

**Principles:**
1. **No I/O** in domain — never reads files or makes network calls
2. **Pure functions** — computation is deterministic, side-effect free
3. **Adapter agnostic** — domain doesn't know about YAML, JSON, CSS, or any format
4. **Dependency rule** — adapters depend inward on domain, never reverse

---

## Crate Structure (9 crates)

| Crate | Purpose | Status |
|-------|---------|--------|
| `artx-core` | Domain: DTCG model, resolver, naming, formats, typography compute, ports | Active |
| `artx-parser` | JSON + YAML parsing → `ResolvedTokenBatch` | Active (new) |
| `artx-generate` | Scale computation, preset ratios, typography generation | Active (new) |
| `artx-source-yaml` | Legacy YAML source adapter (typography-specific) | ⚠️ To be removed |
| `artx-render-css` | CSS custom properties renderer | Active |
| `artx-render-scss` | SCSS variables renderer | Active |
| `artx-render-js` | ES modules renderer | Active |
| `artx-render-json` | JSON renderer | Active |
| `artx-cli` | CLI entry point, config, commands | Active |

All crates under `packages/artx-cli/crates/`.

---

## Domain Layer (`artx-core`)

### Module Structure

```
artx-core/src/
├── lib.rs
├── domain/
│   ├── mod.rs
│   ├── dtcg.rs            # W3C DTCG 2025.10 types: Token, TokenValue, TokenType, ResolvedTokenBatch
│   ├── models.rs          # Legacy models (TypographyInput, ComputedToken) + generic Token/TokenBatch
│   ├── resolver.rs        # Alias resolution, cycle detection, type inheritance
│   ├── naming.rs          # TokenNaming, NamingContext, pattern resolution
│   ├── format.rs          # Number formatting utilities
│   ├── errors.rs          # DomainError enum
│   └── typography/
│       ├── mod.rs
│       └── compute.rs     # compute_all() — legacy path (still used by pipelines/typography.rs)
└── ports/
    ├── mod.rs
    ├── source.rs           # TypographySource trait (legacy, used by artx-source-yaml)
    ├── pipeline.rs         # DomainPipeline trait (used by build.rs)
    └── renderer.rs         # TokenRenderer trait + RenderContext (used by all renderers)
```

### Two Token Models (Coexisting)

**DTCG Model** (`dtcg.rs`) — The target model, used by `artx-parser`, `artx-generate`, `convert`:
```rust
pub struct ResolvedToken { path, name, token_type: TokenType, value: TokenValue, scope, description }
pub struct ResolvedTokenBatch { tokens: Vec<ResolvedToken>, metadata }
pub enum TokenValue { Color(..), Dimension(..), FontFamily(..), Number(..), Typography(..), ... }
```

**Generic Model** (`models.rs`) — Used by the current build pipeline + all renderers:
```rust
pub struct Token { name, group, property, value: String, scope: TokenScope }
pub struct TokenBatch { tokens: Vec<Token> }
pub enum TokenScope { Static, Responsive { viewport } }
```

**Legacy Model** (`models.rs`) — Still used by `compute.rs` / `pipelines/typography.rs`:
```rust
pub struct TypographyInput { base_font_size, scale, types, viewports, breakpoints }
pub struct ComputedToken { name, group, viewport, font_size, line_height }
```

---

## Parser Crate (`artx-parser`)

Parses DTCG token files into `ResolvedTokenBatch`:
- `json_parser.rs` — Flattens JSON hierarchy, extracts `$value`/`$type`
- `yaml_parser.rs` — Same for YAML
- Auto-detects format from file extension
- Used by `artx convert` command

---

## Generator Crate (`artx-generate`)

Produces DTCG tokens from scale configurations:
- `scale.rs` — `ScaleGenerator`: `fontSize = base × ratio^step × multiplier`
- `typography.rs` — `TypographyGenerator::from_preset()` with 8 built-in presets
- Used by `artx generate` command
- **Key principle:** Compiler never sees steps/ratios — only resolved values

---

## Renderer Port & Implementations

```rust
pub trait TokenRenderer {
    fn render(&self, batch: &TokenBatch, naming: &TokenNaming, context: &RenderContext) -> Result<String>;
    fn extension(&self) -> &str;
    fn output_subdir(&self) -> &str;
}
```

All renderers operate on the generic `Token`/`TokenBatch` model.

| Renderer | Output Style | Extension |
|----------|-------------|-----------|
| `CssRenderer` | Two-layer: static custom props + responsive @media | `.css` |
| `ScssRenderer` | Flat SCSS variables with viewport suffix | `.scss` |
| `JsRenderer` | ES module exports in PascalCase | `.mjs` |
| `JsonRenderer` | Nested JSON: name → viewport → properties | `.json` |

---

## CLI Layer (`artx-cli`)

```
artx-cli/src/
├── main.rs              # Entry point, clap subcommands
├── config.rs            # artx.config.yaml loading + path resolution
├── output.rs            # OutputFormat enum, select_renderer()
├── pipelines/
│   ├── mod.rs           # Pipeline registry (match domain → pipeline)
│   └── typography.rs    # TypographyPipeline impl
└── commands/
    ├── mod.rs
    ├── build.rs         # Build: config → pipeline → render → write
    ├── generate.rs      # Generate: scale config → DTCG tokens
    ├── convert.rs       # Convert: parse → resolve → serialize
    ├── validate.rs      # Validate: pipeline.validate()
    ├── init.rs          # Scaffold from templates
    └── clean.rs         # Remove output dirs
```

### Current Build Flow

```
artx.config.yaml → Config → get_pipeline("typography") → TypographyPipeline
    → YamlSource::load_typography() → compute_all() → TokenBatch
    → renderer.render() → fs::write
```

---

## Data Flow Summary

| Command | Flow |
|---------|------|
| `artx build` | config → pipeline (source-yaml → compute → TokenBatch) → render → write |
| `artx generate` | hardcoded config → ScaleGenerator → ResolvedTokenBatch → print/write |
| `artx convert` | parse_file (artx-parser) → resolve_batch → serialize → write |

---

## Scale Preset Packages

8 packages at `packages/artx-typography/scales/{name}/`, each with:
- `package.json`, `index.js`, `index.d.ts`, `tokens.json`, `tokens.yaml`, `README.md`

| Scale | Ratio |
|-------|-------|
| Minor Second | 1.067 |
| Major Second | 1.125 |
| Minor Third | 1.200 |
| Major Third | 1.250 |
| Perfect Fourth | 1.333 |
| Augmented Fourth | 1.414 |
| Perfect Fifth | 1.500 |
| Golden Ratio | 1.618 |

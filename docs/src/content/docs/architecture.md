---
title: Architecture
description: Hexagonal Architecture (Ports & Adapters) — how Nova separates domain logic from sources and outputs.
---

Nova uses **hexagonal architecture** (also called ports & adapters) to separate pure design logic from external concerns like file I/O, YAML parsing, and CSS generation.

## Why Hexagonal?

Design systems have diverse inputs and outputs:

| Inputs (Sources) | Outputs (Renderers) |
|------------------|---------------------|
| YAML config files | CSS custom properties |
| Figma API | SCSS variables |
| Tokens Studio | JavaScript modules |
| JSON files | JSON export |
| Style Dictionary | Tailwind config |

Hexagonal architecture lets us add new sources or renderers without touching the core computation logic.

## The Hexagon

```
   Sources (inbound)              Domain (pure core)           Renderers (outbound)
  ┌─────────────────┐          ┌───────────────────┐         ┌──────────────────┐
  │                 │          │                   │         │                  │
  │  YAML Config   ─┼─────────▶│  Compute Engine  ─┼────────▶│  CSS Properties  │
  │  (active)       │          │                   │         │  (active)        │
  │                 │          │  Token Naming     │         │                  │
  │  Figma API     ─┼─ ─ ─ ─ ▶ │                   │─ ─ ─ ─ ▶│  SCSS Variables  │
  │  (future)       │          │  Domain Models    │         │  (active)        │
  │                 │          │                   │         │                  │
  │  Tokens Studio ─┼─ ─ ─ ─ ▶ │                   │─ ─ ─ ─ ▶│  JS / JSON       │
  │  (future)       │          │                   │         │  (active)        │
  └─────────────────┘          └───────────────────┘         └──────────────────┘
      TokenSource                   Pure logic                  TokenRenderer
        trait                    (no I/O, no serde)               trait
```

## Layers

| Layer | Crate | Purpose |
|-------|-------|---------|
| **Domain** | `generator-core/domain/` | Pure logic — models, naming, computation. No I/O, no serde. |
| **Ports** | `generator-core/ports/` | Rust traits: `TokenSource`, `TokenRenderer`. The contracts. |
| **Source Adapters** | `adapter-yaml` | Parse YAML, map to domain models |
| **Renderer Adapters** | `adapter-css/scss/js/json` | Format tokens for output |
| **CLI** | `cli` | Composition root: config loading, DI wiring, CLI parsing |

## Ports (Contracts)

Ports define the contracts between the domain and adapters.

### TokenSource (inbound)

```rust
pub trait TokenSource {
    /// Load typography configuration and return domain models
    fn load_typography(&self) -> Result<TypographyInput>;
    
    /// Validate the configuration without computing
    fn validate(&self) -> Result<()>;
}
```

### TokenRenderer (outbound)

```rust
pub trait TokenRenderer {
    /// Render computed tokens to output format
    fn render(
        &self,
        tokens: &[ComputedToken],
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String>;
    
    /// File extension (e.g., "css", "scss")
    fn extension(&self) -> &str;
    
    /// Output subdirectory (e.g., "css", "scss")
    fn output_subdir(&self) -> &str;
}
```

## Domain Models

The domain defines pure data structures with no serialization logic:

### TypographyInput

```rust
pub struct TypographyInput {
    pub base_font_size: String,      // e.g., "1.5rem"
    pub scale: f64,                  // e.g., 1.25 (major-third)
    pub types: Vec<TypeDefinition>,  // Token definitions
    pub viewports: Vec<String>,      // e.g., ["vps", "vpm", "vpl"]
    pub breakpoints: HashMap<String, String>, // e.g., {"vps": "576px"}
}
```

### TypeDefinition

```rust
pub struct TypeDefinition {
    pub name: String,                // e.g., "body-copy"
    pub group: String,               // e.g., "body"
    pub step: i32,                   // e.g., 0
    pub responsive: HashMap<String, f64>,   // e.g., {"vps": 1.0, "vpxxl": 1.133}
    pub line_height: HashMap<String, f64>,  // e.g., {"vps": 1.5}
}
```

### ComputedToken

```rust
pub struct ComputedToken {
    pub name: String,         // e.g., "body-copy"
    pub group: String,        // e.g., "body"
    pub viewport: String,     // e.g., "vps"
    pub font_size: String,    // e.g., "1.5rem" (computed)
    pub line_height: f64,     // e.g., 1.5
}
```

## Key Rules

1. **Domain depends on nothing** — no I/O, no serde, no file paths
2. **Ports are traits** — define contracts between layers
3. **Adapters implement ports** — each knows one external format
4. **CLI is the composition root** — wires source → domain → renderer

## Project Structure

```
packages/generator/
├── Cargo.toml                    # Rust workspace root
├── nova.config.yaml              # Dev configuration
└── crates/
    ├── generator-core/           # THE HEXAGON
    │   └── src/
    │       ├── lib.rs
    │       ├── domain/
    │       │   ├── mod.rs
    │       │   ├── models.rs     # Pure data structures
    │       │   ├── errors.rs     # Domain errors
    │       │   ├── naming.rs     # Token naming patterns
    │       │   └── typography/
    │       │       ├── mod.rs
    │       │       └── compute.rs  # Scale computation
    │       └── ports/
    │           ├── mod.rs
    │           ├── source.rs     # TokenSource trait
    │           └── renderer.rs   # TokenRenderer trait
    │
    ├── adapter-yaml/             # Source: DTCG YAML
    │   └── src/
    │       ├── lib.rs
    │       ├── config.rs         # Config file loading
    │       ├── loader.rs         # YAML → domain mapping
    │       └── models.rs         # Serde structs
    │
    ├── adapter-css/              # Renderer: CSS
    ├── adapter-scss/             # Renderer: SCSS
    ├── adapter-js/               # Renderer: JavaScript
    ├── adapter-json/             # Renderer: JSON
    │
    └── cli/                      # Composition root
        └── src/
            ├── main.rs           # CLI entry point
            └── commands/
                └── typo.rs       # typo subcommand
```

## Data Flow

```
1. CLI parses arguments and loads nova.config.yaml
   ↓
2. YAML adapter reads typography.yaml, scales.yaml, breakpoints.yaml
   ↓
3. YAML adapter maps to domain models (TypographyInput)
   ↓
4. Domain computes tokens: fontSize = base × scale^step × responsive
   ↓
5. Domain outputs ComputedToken[] with resolved values
   ↓
6. Renderer adapter formats tokens (CSS, SCSS, etc.)
   ↓
7. CLI writes output file
```

## Adding a New Source Adapter

To add a Figma API adapter:

1. Create `crates/adapter-figma/`
2. Implement `TokenSource` trait
3. Wire it in the CLI based on config

```rust
// crates/adapter-figma/src/lib.rs
pub struct FigmaSource {
    api_key: String,
    file_id: String,
}

impl TokenSource for FigmaSource {
    fn load_typography(&self) -> Result<TypographyInput> {
        // Fetch from Figma API
        // Map to domain models
    }
    
    fn validate(&self) -> Result<()> {
        // Validate API access
    }
}
```

## Adding a New Renderer Adapter

To add a Tailwind config renderer:

1. Create `crates/adapter-tailwind/`
2. Implement `TokenRenderer` trait
3. Add format option to CLI

```rust
// crates/adapter-tailwind/src/lib.rs
pub struct TailwindRenderer;

impl TokenRenderer for TailwindRenderer {
    fn render(&self, tokens: &[ComputedToken], ...) -> Result<String> {
        // Generate tailwind.config.js content
    }
    
    fn extension(&self) -> &str { "js" }
    fn output_subdir(&self) -> &str { "tailwind" }
}
```

## Technology Stack

| Concern | Technology |
|---------|------------|
| Architecture | Hexagonal (Ports & Adapters) |
| Language | Rust 1.70+ |
| CLI | clap 4 |
| Serialization | serde, serde_yaml |
| Error handling | anyhow, thiserror |
| Package | npm (`@nova/generator`) |
| Docs | Astro 5 + Starlight |

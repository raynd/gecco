# Prompt Context — Nova Design System

> Project guide. Hand this to any new thread so they can pick up immediately.

---

## Overview

**Nova** is a hexagonal design system with a Rust CLI (`@nova/generator`) for token generation. The system separates pure design logic (domain) from sources (YAML, Figma) and outputs (CSS, SCSS, JS, JSON) via ports and adapters.

**Key insight:** The CLI is an installable npm package that users pull into their own monorepos.

---

## 1. Project Structure

```
nova/
├── packages/
│   ├── generator/                       # @nova/generator — the hexagonal engine
│   │   ├── package.json                 # npm package entry
│   │   ├── Cargo.toml                   # Rust workspace root
│   │   ├── nova.config.yaml             # Dev config for testing
│   │   ├── bin/nova                     # Node wrapper script
│   │   ├── scripts/postinstall.js       # Build from source if needed
│   │   └── crates/
│   │       ├── generator-core/          # Domain + Ports (the hexagon)
│   │       │   └── src/
│   │       │       ├── domain/
│   │       │       │   ├── models.rs
│   │       │       │   ├── errors.rs
│   │       │       │   ├── naming.rs
│   │       │       │   └── typography/
│   │       │       │       └── compute.rs
│   │       │       └── ports/
│   │       │           ├── source.rs    # TokenSource trait
│   │       │           └── renderer.rs  # TokenRenderer trait
│   │       │
│   │       ├── adapter-yaml/            # Source adapter (DTCG YAML)
│   │       ├── adapter-css/             # Renderer: CSS custom properties
│   │       ├── adapter-scss/            # Renderer: SCSS variables
│   │       ├── adapter-js/              # Renderer: ES modules
│   │       ├── adapter-json/            # Renderer: JSON
│   │       └── cli/                     # Binary: "nova" (composition root)
│   │           └── src/
│   │               ├── main.rs          # Entry point, dispatches to commands
│   │               ├── workspace.rs     # nova.config.yaml loading
│   │               ├── output.rs        # Renderer selection utilities
│   │               └── commands/        # Domain command modules
│   │                   ├── mod.rs
│   │                   └── typo.rs      # Typography commands
│   │
│   └── foundation/                      # Design foundations (input specs)
│       ├── typography/
│       │   └── src/
│       │       ├── typography.yaml      # DTCG token definitions
│       │       └── scales.yaml          # Modular scale presets
│       ├── breakpoints/
│       │   └── src/
│       │       └── breakpoints.yaml     # Viewport breakpoints
│       ├── colors/                      # (placeholder)
│       └── spacing/                     # (placeholder)
│
├── docs/                                # Astro 5 + Starlight documentation
├── .prompt/                             # Prompt context files
├── package.json                         # Monorepo root
└── pnpm-workspace.yaml
```

---

## 2. Installation & Usage

### For Users (in their own monorepo)

```sh
# Install the generator
pnpm add -D @nova/generator

# Create nova.config.yaml pointing to your token definitions
# Run commands
nova typo validate
nova typo build --format css
nova typo build --format scss
nova typo build --format js
nova typo build --format json
```

### For Development (in this repo)

```sh
# Build the CLI
cd packages/generator && cargo build

# Run tests
cd packages/generator && cargo test

# Validate config
cd packages/generator && cargo run --bin nova -- typo validate

# Generate tokens
cd packages/generator && cargo run --bin nova -- typo build --dry-run
cd packages/generator && cargo run --bin nova -- typo build --format css
```

---

## 3. Architecture — Hexagonal (Ports & Adapters)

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

### Layers

| Layer | Crate | Purpose |
|-------|-------|---------|
| **Domain** | `generator-core` (`domain/`) | Pure logic — models, naming, computation. No I/O, no serde. |
| **Ports** | `generator-core` (`ports/`) | Rust traits: `TokenSource`, `TokenRenderer`. The contracts. |
| **Source Adapters** | `adapter-yaml` | Parse YAML, map to domain models |
| **Renderer Adapters** | `adapter-css/scss/js/json` | Format tokens for output |
| **CLI** | `cli` | Composition root: config loading, DI wiring, CLI parsing |

### Key Rules

1. **Domain depends on nothing** — no I/O, no serde, no file paths
2. **Ports are traits** — define contracts between layers
3. **Adapters implement ports** — each knows one external format
4. **CLI is the composition root** — wires source → domain → renderer

---

## 4. Typography Computation

### Formula

```
fontSize[viewport] = base × scale^step × responsive[viewport]
```

- **base** — Base font size (e.g., "1.5rem" at step 0)
- **scale** — Modular scale ratio (e.g., 1.25 for major-third)
- **step** — Token's position on scale (0 = base, negative = smaller, positive = larger)
- **responsive** — Per-token, per-viewport multipliers

### Example

Atlas at vpxxl: `1.5rem × 1.25^6 × 2.4 = 13.73rem`

### YAML Format (DTCG-compliant)

```yaml
$schema: "https://www.designtokens.org/schemas/2025.10/format.json"
$type: typography

typography:
  $extensions:
    ds:
      scale: major-third    # 1.250
      base:
        fontSize: 1.5rem

  body-copy:
    $type: typography
    $extensions:
      ds:
        group: body
        step: 0
        responsive:
          vps: 1
          vpxxl: 1.133
        lineHeight:
          vps: 1.5
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 400

  atlas:
    $type: typography
    $extensions:
      ds:
        group: display
        step: 6
        responsive:
          vps: 1
          vpxxl: 2.4        # Dramatic scaling for large viewports
        lineHeight:
          vps: 1.1
          vpxxl: 1.0
```

---

## 5. Configuration

### nova.config.yaml

```yaml
typo:
  config: ../foundation/typography/src/typography.yaml
  scales: ../foundation/typography/src/scales.yaml
  breakpoints: ../foundation/breakpoints/src/breakpoints.yaml
  output: ../foundation/typography/build
  filename: typo
  prefix: ds
  subject: type
  naming:
    static: "{prefix}-{subject}-{name}-{property}-{viewport}"
    working: "{prefix}-{subject}-{name}-{property}"
```

---

## 6. Domain Models

### `generator-core/src/domain/models.rs`

| Model | Purpose |
|-------|---------|
| `TypeDefinition` | Token with step, responsive multipliers, line-heights |
| `TypographyInput` | Input contract: base font size, scale, types, viewports, breakpoints |
| `ComputedToken` | Output: name, group, viewport, font-size (String), line-height |

### Traits (`generator-core/src/ports/`)

```rust
// Source adapter contract
pub trait TokenSource {
    fn load_typography(&self) -> Result<TypographyInput>;
    fn validate(&self) -> Result<()>;
}

// Renderer adapter contract
pub trait TokenRenderer {
    fn render(&self, tokens: &[ComputedToken], naming: &TokenNaming, context: &RenderContext) -> Result<String>;
    fn extension(&self) -> &str;
    fn output_subdir(&self) -> &str;
}
```

---

## 7. Modular Scale Presets

Defined in `foundation/typography/src/scales.yaml`:

| Preset | Ratio | Use Case |
|--------|-------|----------|
| `minor-second` | 1.067 | Subtle |
| `major-second` | 1.125 | Gentle |
| `minor-third` | 1.200 | Balanced |
| `major-third` | 1.250 | Classic |
| `perfect-fourth` | 1.333 | Editorial |
| `augmented-fourth` | 1.414 | Dramatic (√2) |
| `perfect-fifth` | 1.500 | Bold |
| `golden-ratio` | 1.618 | Classical (φ) |

---

## 8. Output Examples

### CSS (two-layer responsive)

```css
/* Layer 1: Static values */
:root {
  --ds-type-body-copy-font-size-vps: 1.5rem;
  --ds-type-body-copy-font-size-vpxxl: 1.7rem;
}

/* Layer 2: Working tokens (switch via media queries) */
:root {
  --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vps);
}

@media (min-width: 1920px) {
  :root {
    --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vpxxl);
  }
}
```

Components use working tokens: `font-size: var(--ds-type-body-copy-font-size);`

---

## 9. Tech Stack

| Concern | Technology |
|---------|------------|
| Architecture | Hexagonal (Ports & Adapters) |
| CLI | Rust (clap 4, serde, serde_yaml, anyhow, thiserror) |
| Domain | `generator-core` crate — pure logic |
| Package | npm (`@nova/generator`) with Rust binary |
| Docs | Astro 5 + Starlight |

---

## 10. Next Steps / Open Work

### Completed ✅
- Hexagonal architecture with multi-crate Rust workspace
- Typography domain with modular scale + responsive multipliers
- DTCG-compliant YAML format
- All renderers (CSS, SCSS, JS, JSON)
- npm package structure with postinstall build

### Remaining
- **Publish to npm** — Set up CI/CD for cross-platform binary builds
- **`nova init` command** — Scaffold starter config files
- **Future domains** — Colors, spacing, motion
- **Future source adapters** — Figma API, Tokens Studio
- **Future renderer adapters** — DTCG JSON export, Tailwind config

---

## 11. Quick Reference

```sh
# From packages/generator/
cargo build                              # Build CLI
cargo test                               # Run tests
cargo run --bin nova -- typo validate    # Validate config
cargo run --bin nova -- typo build       # Generate CSS
cargo run --bin nova -- typo build --format scss --dry-run  # Preview SCSS

# From repo root
pnpm install                             # Install dependencies
pnpm -F @nova/generator build            # Build via npm script
```

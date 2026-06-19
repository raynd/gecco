# @artx/generator

**Rust-powered CLI for design token generation**

The Artx generator is the hexagonal engine that computes design tokens from DTCG-compliant YAML and outputs CSS, SCSS, JS, and JSON.

## Installation

### From npm (coming soon)

```sh
# npm
npm install -D @artx/generator

# pnpm
pnpm add -D @artx/generator
```

### From source

```sh
cd packages/generator
cargo build --release

# Run directly
cargo run --bin artx -- --help

# Or install globally
cargo install --path crates/cli
```

## Quick Start

1. **Create configuration** (`artx.config.yaml`):

```yaml
typo:
  config: ./tokens/typography.yaml
  scales: ./tokens/scales.yaml
  breakpoints: ./tokens/breakpoints.yaml
  output: ./build
  filename: typo
  prefix: ds
  subject: type
  naming:
    static: "{prefix}-{subject}-{name}-{property}-{viewport}"
    working: "{prefix}-{subject}-{name}-{property}"
```

2. **Run commands**:

```sh
artx typo validate               # Check configuration
artx typo build                  # Generate CSS (default)
artx typo build --format scss    # Generate SCSS
artx typo build --format js      # Generate ES modules
artx typo build --format json    # Generate JSON
artx typo build --dry-run        # Preview output
```

## Commands

| Command | Description |
|---------|-------------|
| `artx typo validate` | Validate YAML configuration |
| `artx typo build` | Generate typography tokens (CSS default) |
| `artx typo build --format <fmt>` | Generate specific format |
| `artx typo build --dry-run` | Print to stdout without writing |
| `artx typo clean` | Remove generated files |

### Output Formats

| Format | File | Description |
|--------|------|-------------|
| `css` | `typo.css` | CSS custom properties with media queries |
| `scss` | `typo.scss` | SCSS variables and mixins |
| `js` | `typo.mjs` | ES module exports |
| `json` | `typo.json` | Structured JSON |

## Typography YAML Format

Artx uses DTCG-compliant YAML with vendor extensions for computation:

```yaml
$schema: "https://www.designtokens.org/schemas/2025.10/format.json"
$type: typography
$description: "Typography design tokens"

# Font families
font:
  family:
    sans:
      $type: fontFamily
      $value: ["Inter", "ui-sans-serif", "system-ui", "sans-serif"]
      $description: "Primary sans-serif font stack"

# Typography system
typography:
  $type: typography
  $extensions:
    ds:
      scale: major-third    # 1.250 — relationship between type sizes
      base:
        fontSize: 1.5rem    # Step 0 base (mobile-first)

  # Token definition
  body-copy:
    $type: typography
    $description: "Standard body text — baseline (step 0)"
    $extensions:
      ds:
        group: body
        step: 0                    # Position in modular scale
        responsive:                # Per-viewport multipliers
          vps: 1                   # 1.5rem at mobile
          vpm: 1.067               # 1.6rem at tablet
          vpxxl: 1.133             # 1.7rem at large desktop
        lineHeight:                # Per-viewport line heights
          vps: 1.5
          vpxxl: 1.5
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 400
      letterSpacing: "0"

  # Display heading with dramatic responsive scaling
  atlas:
    $type: typography
    $description: "Display heading — extra large"
    $extensions:
      ds:
        group: display
        step: 6
        responsive:
          vps: 1                   # 5.72rem at mobile
          vpxxl: 2.4               # 13.73rem at large desktop
        lineHeight:
          vps: 1.1
          vpxxl: 1.0
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 800
      letterSpacing: "-0.03em"
```

## Computation Formula

```
fontSize[viewport] = base × scale^step × responsive[viewport]
```

### Example: Atlas at vpxxl

```
base (1.5rem) × scale^6 (1.25^6 = 3.81) × responsive (2.4) = 13.73rem
```

### Modular Scale Presets

Defined in `scales.yaml`:

| Preset | Ratio | Use Case |
|--------|-------|----------|
| `minor-second` | 1.067 | Subtle, compact |
| `major-second` | 1.125 | Gentle progression |
| `minor-third` | 1.200 | Balanced, versatile |
| `major-third` | 1.250 | Classic typographic |
| `perfect-fourth` | 1.333 | Strong contrast |
| `augmented-fourth` | 1.414 | Dramatic (√2) |
| `perfect-fifth` | 1.500 | Bold contrast |
| `golden-ratio` | 1.618 | Classical (φ) |

## Architecture

Artx uses **hexagonal architecture** (ports & adapters):

```
packages/generator/
├── Cargo.toml                    # Rust workspace root
├── artx.config.yaml              # Dev configuration
└── crates/
    ├── generator-core/           # THE HEXAGON
    │   └── src/
    │       ├── domain/           # Pure logic (models, naming, compute)
    │       │   ├── models.rs
    │       │   ├── errors.rs
    │       │   ├── naming.rs
    │       │   └── typography/
    │       │       └── compute.rs
    │       └── ports/            # Trait contracts
    │           ├── source.rs     # TokenSource
    │           └── renderer.rs   # TokenRenderer
    │
    ├── adapter-yaml/             # Source adapter (DTCG YAML)
    ├── adapter-css/              # Renderer: CSS custom properties
    ├── adapter-scss/             # Renderer: SCSS variables
    ├── adapter-js/               # Renderer: ES modules
    ├── adapter-json/             # Renderer: JSON
    └── cli/                      # Composition root ("artx" binary)
```

### Ports (Contracts)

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

### Key Rules

1. **Domain depends on nothing** — no I/O, no serde, no file paths
2. **Ports are traits** — define contracts between layers
3. **Adapters implement ports** — each knows one external format
4. **CLI is composition root** — wires source → domain → renderer

## CSS Output

The generated CSS uses a two-layer system:

```css
/* Layer 1: Static values with viewport suffix */
:root {
  --ds-type-body-copy-font-size-vps: 1.5rem;
  --ds-type-body-copy-font-size-vpm: 1.6rem;
  --ds-type-body-copy-font-size-vpxxl: 1.7rem;
}

/* Layer 2: Working tokens (switch via media queries) */
:root {
  --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vps);
}

@media (min-width: 768px) {
  :root {
    --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vpm);
  }
}

@media (min-width: 1920px) {
  :root {
    --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vpxxl);
  }
}
```

**Usage:** Components use working tokens — responsive switching is automatic:

```css
.body-text {
  font-size: var(--ds-type-body-copy-font-size);
  line-height: var(--ds-type-body-copy-line-height);
}
```

## Testing

```sh
cargo test    # 11 tests pass
```

## Future Work

- [ ] `artx init` command for scaffolding
- [ ] Cross-platform prebuilt binaries
- [ ] Colors domain (`artx colors build`)
- [ ] Spacing domain (`artx spacing build`)
- [ ] Figma API source adapter
- [ ] Tokens Studio source adapter
- [ ] Tailwind config renderer

## License

MIT

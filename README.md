# Nova

**Hexagonal design system with Rust CLI for token generation**

Nova separates design logic from sources and outputs using ports and adapters. The CLI (`@nova/generator`) is an npm-installable package that generates responsive typography tokens from DTCG-compliant YAML.

```
┌─────────────────┐     ┌───────────────────┐     ┌──────────────────┐
│  YAML Config    │────▶│  Compute Engine   │────▶│  CSS / SCSS /    │
│  (DTCG format)  │     │  (pure domain)    │     │  JS / JSON       │
└─────────────────┘     └───────────────────┘     └──────────────────┘
    TokenSource              Domain                  TokenRenderer
```

## Project Structure

```
nova/
├── packages/
│   ├── generator/                    # @nova/generator — the hexagonal engine
│   │   ├── package.json              # npm package
│   │   ├── Cargo.toml                # Rust workspace
│   │   ├── nova.config.yaml          # Dev config
│   │   └── crates/
│   │       ├── generator-core/       # Domain + Ports (the hexagon)
│   │       ├── adapter-yaml/         # YAML source adapter
│   │       ├── adapter-css/          # CSS renderer
│   │       ├── adapter-scss/         # SCSS renderer
│   │       ├── adapter-js/           # JS renderer
│   │       ├── adapter-json/         # JSON renderer
│   │       └── cli/                  # "nova" binary
│   │
│   └── foundation/                   # Design token definitions
│       ├── typography/               # ✅ Active — fonts, scales, responsive
│       │   ├── src/typography.yaml   # DTCG token definitions
│       │   ├── src/scales.yaml       # Modular scale presets
│       │   └── build/                # Generated output
│       ├── breakpoints/              # ✅ Active — viewport breakpoints
│       │   └── src/breakpoints.yaml
│       ├── colors/                   # 🚧 Planned
│       └── spacing/                  # 🚧 Planned
│
├── docs/                             # Astro 5 + Starlight documentation
├── package.json                      # Monorepo root
└── pnpm-workspace.yaml
```

## Quick Start

### Prerequisites

- [Node.js](https://nodejs.org/) >= 18
- [pnpm](https://pnpm.io/) >= 9
- [Rust](https://www.rust-lang.org/) >= 1.70

### Install & Build

```sh
pnpm install

# Build the CLI and generate tokens
cd packages/generator
cargo build
cargo run --bin nova -- typo build --format css
```

## CLI Commands

```sh
# From packages/generator/

# Validate configuration
cargo run --bin nova -- typo validate

# Generate tokens
cargo run --bin nova -- typo build                   # CSS (default)
cargo run --bin nova -- typo build --format scss     # SCSS
cargo run --bin nova -- typo build --format js       # ES modules
cargo run --bin nova -- typo build --format json     # JSON

# Preview without writing
cargo run --bin nova -- typo build --dry-run
```

**Output:** `packages/foundation/typography/build/{css,scss,js,json}/typo.*`

## Typography System

Nova computes responsive typography using modular scales:

```
fontSize[viewport] = base × scale^step × responsive[viewport]
```

### Example: Atlas (display heading)

```yaml
atlas:
  $extensions:
    ds:
      step: 6
      responsive:
        vps: 1        # 1× at mobile
        vpxxl: 2.4    # 2.4× at large desktop
```

With `base: 1.5rem` and `scale: major-third (1.25)`:
- **vps:** `1.5 × 1.25^6 × 1 = 5.72rem`
- **vpxxl:** `1.5 × 1.25^6 × 2.4 = 13.73rem`

## Architecture

Nova uses **hexagonal architecture** (ports & adapters):

| Layer | Crate | Purpose |
|-------|-------|---------|
| **Domain** | `generator-core` | Pure logic — models, naming, computation |
| **Ports** | `generator-core` | Traits: `TokenSource`, `TokenRenderer` |
| **Source Adapters** | `adapter-yaml` | Parse YAML, map to domain models |
| **Renderer Adapters** | `adapter-css/scss/js/json` | Format tokens for output |
| **CLI** | `cli` | Composition root, wires adapters |

### Key Rules

1. **Domain depends on nothing** — no I/O, no serde
2. **Ports are traits** — contracts between layers
3. **Adapters implement ports** — each knows one format
4. **CLI is the composition root** — wires everything together

## DTCG Compliance

Token definitions follow the [W3C Design Tokens Community Group](https://www.designtokens.org/) format:

```yaml
$schema: "https://www.designtokens.org/schemas/2025.10/format.json"
$type: typography

typography:
  $extensions:
    ds:
      scale: major-third
      base:
        fontSize: 1.5rem

  body-copy:
    $type: typography
    $description: "Standard body text"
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
```

## Documentation

```sh
pnpm dev:docs    # Start docs server (port 4321)
```

## Testing

```sh
cd packages/generator
cargo test       # Run all tests (11 tests)
```

## Roadmap

- [x] Typography domain with modular scales
- [x] Responsive multipliers per token
- [x] DTCG-compliant YAML format
- [x] CSS, SCSS, JS, JSON renderers
- [x] Breakpoints as separate foundation package
- [ ] `nova init` command for scaffolding
- [ ] Colors domain
- [ ] Spacing domain
- [ ] Figma API source adapter
- [ ] npm package publishing with prebuilt binaries

## License

MIT

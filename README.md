# Artx

**Design system CLI for token generation**

Artx is a tool for generating design tokens (CSS, SCSS, JS, JSON) from DTCG-compliant YAML configuration. Built with Rust for speed and reliability.

```
┌─────────────────┐     ┌───────────────────┐     ┌──────────────────┐
│  YAML / Figma   │────▶│  Compute Engine   │────▶│  CSS / SCSS /    │
│  (sources)      │     │  (pure domain)    │     │  JS / JSON       │
└─────────────────┘     └───────────────────┘     └──────────────────┘
    TokenSource              Domain                  TokenRenderer
```

## Quick Start

### Create a New Project

```bash
# Scaffold a new design system
npx create-artx my-design-system
cd my-design-system

# Generate tokens
artx build

# Output is in ./build/
```

### Manual Setup

```bash
# Install the CLI
npm install -g @artx/cli

# Create config
cat > artx.config.yaml << EOF
settings:
  prefix: "ds"

domains:
  typography:
    source:
      type: yaml
      config: ./tokens/typography.yaml
    output:
      directory: typography
      formats: [css, scss, js, json]
    subject: type
EOF

# Generate tokens
artx build
```

## Project Structure

```
artx/
├── bin/
│   └── artx/                    # Rust CLI (artx-cli)
│       └── crates/
│           ├── artx-core/       # Domain + Ports (hexagonal core)
│           ├── artx-source-yaml/# YAML source adapter
│           ├── artx-render-*/   # Output renderers (CSS, SCSS, JS, JSON)
│           └── artx-cli/        # Binary entry point
│
├── packages/
│   └── create-artx/             # npx create-artx scaffolder
│
├── packages/artx-create/templates/ # Starter templates
│   ├── default/                    # Full typography setup
│   └── minimal/                    # Lightweight starter
│
├── schemas/                     # JSON schemas for validation
│
├── docs/                        # Documentation (Starlight)
│
└── examples/
    └── artx-foundation/         # Reference implementation
```

## CLI Commands

```bash
# Build all domains
artx build

# Build specific domain
artx build typography

# Override output format
artx build typography --format css

# Preview without writing files
artx build --dry-run

# Validate configuration
artx validate

# Clean generated files
artx clean

# Initialize new project (alternative to create-artx)
artx init
```

## Configuration

### `artx.config.yaml`

```yaml
# Artx Configuration
# See: https://github.com/raynd/artx

settings:
  prefix: "ds"                    # Token prefix
  output: ./build

domains:
  typography:
    source:
      type: yaml
      config: ./tokens/typography.yaml
      scales: ./tokens/scales.yaml
      breakpoints: ./tokens/breakpoints.yaml
    
    output:
      directory: typography
      filename: tokens
      formats: [css, scss, js, json]
    
    naming:
      static: "{prefix}-type-{name}-{property}-{viewport}"
      working: "{prefix}-type-{name}-{property}"
    
    subject: type
```

### Token Definition (`typography.yaml`)

Token files follow the [DTCG specification](https://www.designtokens.org/tr/2025.10/format/):

```yaml
# Typography Tokens
# DTCG-compliant: https://www.designtokens.org/tr/2025.10/format/

$type: typography

font:
  family:
    sans:
      $type: fontFamily
      $value: ["system-ui", "-apple-system", "sans-serif"]

typography:
  $type: typography
  $extensions:
    ds:
      scale: major-third          # 1.25 ratio
      base:
        fontSize: 1rem

  body:
    $type: typography
    $description: "Standard body text"
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 400
    $extensions:
      ds:
        group: body
        step: 0                   # Base size
        responsive:
          sm: 1                   # 1× at mobile
          xl: 1.125               # 1.125× at desktop
        lineHeight:
          sm: 1.5

  heading:
    $type: typography
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 700
    $extensions:
      ds:
        group: heading
        step: 2                   # 2 steps up the scale
        responsive:
          sm: 1
          xl: 1.4
        lineHeight:
          sm: 1.2
```

## Architecture

Artx uses **hexagonal architecture** (ports & adapters):

| Layer | Crate | Purpose |
|-------|-------|---------|
| **Domain** | `artx-core` | Pure logic — models, naming, computation |
| **Ports** | `artx-core` | Traits: `TokenSource`, `TokenRenderer` |
| **Source Adapters** | `artx-source-yaml` | Parse YAML, map to domain models |
| **Renderer Adapters** | `artx-render-*` | Format tokens for output |
| **CLI** | `artx-cli` | Composition root, wires adapters |

### Key Principles

1. **Domain depends on nothing** — no I/O, no serde
2. **Ports are traits** — contracts between layers
3. **Adapters implement ports** — each knows one format
4. **CLI is the composition root** — wires everything together

## Typography Computation

```
fontSize[viewport] = base × scale^step × responsive[viewport]
```

- **base**: Base font size at step 0 (e.g., `1rem`)
- **scale**: Modular ratio (e.g., `1.25` for major-third)
- **step**: Position in scale (negative = smaller, positive = larger)
- **responsive**: Per-viewport multiplier

## Development

### Prerequisites

- [Rust](https://www.rust-lang.org/) >= 1.70
- [Node.js](https://nodejs.org/) >= 18
- [pnpm](https://pnpm.io/) >= 9

### Build

```bash
# Build CLI
pnpm build:cli

# Run tests
pnpm test:cli

# Build scaffolder
pnpm build:create-artx

# Build docs
pnpm build:docs
```

### Project Layout

- **`bin/artx/`** — Rust CLI workspace
- **`packages/create-artx/`** — npm scaffolding package
- **`packages/artx-create/templates/`** — Starter templates for new projects
- **`schemas/`** — JSON schemas for validation
- **`examples/artx-foundation/`** — Reference implementation
- **`docs/`** — Starlight documentation

## Contributing

This project uses **GitHub Flow** with **conventional commits**.

### Branch Strategy

- **`main`** — Always deployable, all development happens here (protected)
- **`feature/*`** — Short-lived branches for new features (e.g., `feature/shadow-tokens`)
- **`fix/*`** — Bug fixes (e.g., `fix/css-validation`)

### Workflow

1. Create feature branch from `main`:
   ```bash
   git checkout main
   git pull origin main
   git checkout -b feature/my-feature
   ```

2. Commit with conventional format:
   ```bash
   git commit -m "feat: add color token support"
   git commit -m "fix: resolve css parsing error"
   git commit -m "chore: upgrade dependencies"
   ```

3. Push and create Pull Request:
   ```bash
   git push origin feature/my-feature
   # Create PR to main via GitHub
   ```

4. After merge, delete feature branch:
   ```bash
   git checkout main
   git pull origin main
   git branch -d feature/my-feature
   ```

5. Create releases by tagging `main`:
   ```bash
   git tag v0.5.0
   git push origin v0.5.0
   ```

### Commit Types

- `feat` — New feature
- `fix` — Bug fix
- `chore` — Build, dependencies, tooling
- `docs` — Documentation
- `style` — Formatting only
- `refactor` — Code refactor
- `perf` — Performance improvement
- `test` — Test changes
- `ci` — CI/CD configuration

Pre-commit hooks enforce branch names and commit format.

## Roadmap

- [x] Typography domain with modular scales
- [x] Responsive multipliers per token
- [x] DTCG-compliant YAML format
- [x] CSS, SCSS, JS, JSON renderers
- [x] Hexagonal architecture
- [ ] `artx init` command
- [ ] `create-artx` scaffolder
- [ ] Colors domain
- [ ] Spacing domain
- [ ] Figma API source adapter
- [ ] npm package publishing

## License

MIT

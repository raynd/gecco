# Prompt Context — Artx Design System

> **Purpose:** Hand this file to any AI assistant (Claude, GPT, Gemini, etc.) to provide full project context for continued development.

---

## Quick Start for AI Assistants

```sh
# Verify the project works
cd packages/generator && cargo test      # 11 tests pass
cd packages/generator && cargo run --bin artx -- typo validate
pnpm build:web                           # Builds Astro site

# Key commands
pnpm dev:web          # Start web app dev server
pnpm lint             # Biome linting
pnpm check            # Lint + format
```

---

## 1. Project Overview

**Artx** is a design system with two main parts:

1. **Generator CLI** (`@artx/generator`) — Rust CLI that computes design tokens from YAML and outputs CSS/SCSS/JS/JSON
2. **Web App** (`@artx/web`) — Astro site showcasing foundations and components

### Architecture Principle

**Hexagonal Architecture (Ports & Adapters):**
- Domain logic is pure (no I/O)
- Sources (YAML, future: Figma) implement `TokenSource` trait
- Renderers (CSS, SCSS, etc.) implement `TokenRenderer` trait
- CLI wires everything together

---

## 2. Project Structure

```
artx/
├── packages/
│   ├── generator/                  # @artx/generator — Rust CLI
│   │   ├── Cargo.toml              # Rust workspace
│   │   ├── artx.config.yaml        # Dev config
│   │   └── crates/
│   │       ├── generator-core/     # Domain + Ports (pure logic)
│   │       ├── adapter-yaml/       # YAML source adapter
│   │       ├── adapter-css/        # CSS renderer
│   │       ├── adapter-scss/       # SCSS renderer
│   │       ├── adapter-js/         # JS renderer
│   │       ├── adapter-json/       # JSON renderer
│   │       └── cli/                # Binary entry point
│   │
│   ├── artx-web/                   # @artx/web — Astro showcase site
│   │   ├── astro.config.mjs
│   │   ├── markdoc.config.mjs      # Custom Markdoc tags
│   │   └── src/
│   │       ├── components/         # Astro components
│   │       ├── layouts/            # LayoutSinglePane, LayoutDualPane
│   │       ├── pages/              # Routes
│   │       ├── scripts/            # TypeScript (resizer.ts)
│   │       └── styles/             # Global CSS with tokens
│   │
│   └── foundation/                 # Design token sources
│       ├── typography/             # DTCG YAML definitions
│       ├── breakpoints/
│       ├── colors/                 # (planned)
│       └── spacing/                # (planned)
│
├── docs/                           # Starlight technical docs
├── biome.json                      # Linting + formatting config
└── package.json                    # Monorepo root
```

---

## 3. Tech Stack

| Area | Technology |
|------|------------|
| Monorepo | pnpm workspaces |
| Generator | Rust (clap, serde, anyhow, thiserror) |
| Web App | Astro 5 + Markdoc |
| Docs | Astro Starlight |
| Linting | Biome |
| Language | TypeScript (strict) |

---

## 4. Generator CLI

### Token Computation Formula

```
fontSize[viewport] = base × scale^step × responsive[viewport]
```

### CLI Commands

```sh
artx typo validate              # Validate config
artx typo build                 # Generate CSS (default)
artx typo build --format scss   # Generate SCSS
artx typo build --format js     # Generate ES module
artx typo build --format json   # Generate JSON
artx typo build --dry-run       # Preview without writing
artx typo clean                 # Remove generated files
```

### Key Domain Models (`generator-core/src/domain/models.rs`)

```rust
pub struct TypeDefinition {
    pub name: String,
    pub group: String,
    pub step: i32,
    pub responsive: HashMap<String, f64>,
    pub line_height: HashMap<String, f64>,
}

pub struct TypographyInput {
    pub base_font_size: String,
    pub scale: f64,
    pub types: Vec<TypeDefinition>,
    pub viewports: Vec<String>,
    pub breakpoints: HashMap<String, String>,
}

pub struct ComputedToken {
    pub name: String,
    pub group: String,
    pub viewport: String,
    pub font_size: String,
    pub line_height: f64,
}
```

### Port Traits (`generator-core/src/ports/`)

```rust
pub trait TokenSource {
    fn load_typography(&self) -> Result<TypographyInput>;
    fn validate(&self) -> Result<()>;
}

pub trait TokenRenderer {
    fn render(&self, tokens: &[ComputedToken], naming: &TokenNaming, context: &RenderContext) -> Result<String>;
    fn extension(&self) -> &str;
    fn output_subdir(&self) -> &str;
}
```

---

## 5. Web App (`@artx/web`)

### Layouts

| Layout | Structure | Use Case |
|--------|-----------|----------|
| `LayoutSinglePane` | header / sidebar \| main / footer | Default pages |
| `LayoutDualPane` | header / sidebar \| main \| secondary / footer | Split views |

**Features:**
- Resizable panes (drag dividers)
- Persistent widths (localStorage)
- Keyboard support (arrow keys)
- Responsive (stacks on mobile)

### Key Components

| Component | Purpose |
|-----------|---------|
| `AppHeader.astro` | Logo, nav, actions |
| `AppSidebar.astro` | Collapsible nav sections |
| `AppFooter.astro` | Copyright, links |
| `Resizer.astro` | Draggable panel divider |
| `TypeScale.astro` | Live typography demo |

### Pages

- `/` — Home with hero, features, quick start
- `/foundations/typography` — Type scale visualization
- `/foundations/breakpoints` — Viewport definitions

---

## 6. Configuration Files

### `artx.config.yaml` (Generator)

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

### `biome.json` (Linting)

- Indent: 2 spaces
- Quotes: single
- Semicolons: always
- Line width: 100

---

## 7. Token Output

### CSS (two-layer responsive)

```css
/* Static layer: all viewport values */
:root {
  --ds-type-body-copy-font-size-vps: 1.5rem;
  --ds-type-body-copy-font-size-vpxxl: 1.7rem;
}

/* Working layer: switches at breakpoints */
:root {
  --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vps);
}

@media (min-width: 1920px) {
  :root {
    --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vpxxl);
  }
}
```

**Usage:** `font-size: var(--ds-type-body-copy-font-size);`

---

## 8. Development Commands

```sh
# Root level
pnpm install              # Install all dependencies
pnpm dev:web              # Start web app (localhost:4321)
pnpm build:web            # Build web app
pnpm lint                 # Check with Biome
pnpm check                # Lint + format

# Generator (from packages/generator/)
cargo build               # Build CLI
cargo test                # Run tests
cargo run --bin artx -- typo validate
cargo run --bin artx -- typo build --format css
```

---

## 9. Current State

### ✅ Completed

- Hexagonal architecture (Rust)
- Typography domain with modular scales
- Responsive multipliers per viewport
- All renderers (CSS, SCSS, JS, JSON)
- Web app with resizable layouts
- TypeScript + Biome setup

### 🚧 In Progress / Planned

- Colors domain
- Spacing domain
- Component library
- `artx init` command
- Figma API source adapter
- npm publishing with prebuilt binaries

---

## 10. Code Conventions

### Rust (Generator)

- Domain code has no I/O or serde
- Adapters implement port traits
- Use `anyhow` for errors in CLI, `thiserror` for domain errors
- Tests in same file as implementation

### TypeScript (Web)

- Strict mode enabled
- Use `@components/*` and `@layouts/*` path aliases
- Astro components use TypeScript frontmatter
- Props interfaces for all components

### CSS

- Use design tokens: `var(--ds-type-*)`
- Semantic color tokens: `var(--artx-color-*)`
- Mobile-first responsive

---

## 11. File Naming

| Type | Convention | Example |
|------|------------|---------|
| Astro pages | kebab-case | `typography.astro` |
| Astro components | PascalCase | `TypeScale.astro` |
| Astro layouts | PascalCase with Layout prefix | `LayoutSinglePane.astro` |
| TypeScript | camelCase | `resizer.ts` |
| Rust | snake_case | `compute.rs` |

---

## 12. Quick Reference

### Typography Scale (11 tokens)

| Name | Step | Group | Use Case |
|------|------|-------|----------|
| minion | -4 | small | Legal, footnotes |
| brevier | -3 | small | Badges, overlines |
| long-primer | -2 | small | Captions |
| pica | -1 | body | Secondary text |
| body-copy | 0 | body | **Baseline** |
| great-primer | +1 | body | Lead paragraphs |
| double-pica | +2 | heading | h4 |
| paragon | +3 | heading | h3 |
| trafalgar | +4 | heading | h2 |
| canon | +5 | display | h1 |
| atlas | +6 | display | Hero |

### Breakpoints

| Name | Min Width |
|------|-----------|
| vps | 576px |
| vpm | 768px |
| vpl | 992px |
| vpxl | 1200px |
| vpxxl | 1920px |

---

## 13. Repository

**GitHub:** `git@github.com:raynd/artx.git`

```sh
git clone git@github.com:raynd/artx.git
cd artx
pnpm install
pnpm dev:web
```

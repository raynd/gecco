# Prompt Context — Artx

> **Purpose:** Provide full project context to any AI assistant for continued development.

---

## Quick Start

```sh
pnpm install              # Install dependencies
pnpm test:cli             # Run Rust tests (16 pass)
pnpm cli --help           # Run CLI via cargo (dev mode)
pnpm dev:website          # Run website locally
```

---

## Overview

**Artx** is a design token compiler that generates production-ready code from DTCG-compliant sources. It compiles tokens from YAML (with Figma support coming) into CSS, SCSS, JavaScript, and JSON.

**Key Distinction:** Artx is a **tool to build design systems** (like Style Dictionary), not a design system itself. It's framework-agnostic and platform-agnostic.

---

## Project Structure

```
artx/
├── packages/
│   ├── artx-cli/                 # Rust CLI (@raynd/artx-cli)
│   │   ├── Cargo.toml
│   │   ├── package.json          # npm wrapper
│   │   ├── scripts/postinstall.js
│   │   └── crates/
│   │       ├── artx-core/        # Domain + Ports (pure logic)
│   │       ├── artx-source-yaml/ # YAML source adapter
│   │       ├── artx-render-css/  # CSS renderer
│   │       ├── artx-render-scss/ # SCSS renderer
│   │       ├── artx-render-js/   # JS renderer
│   │       ├── artx-render-json/ # JSON renderer
│   │       └── artx-cli/         # CLI entry point
│   │
│   ├── artx-create/              # Scaffolder (@raynd/artx-create)
│   │   ├── src/                  # TypeScript source
│   │   └── dist/                 # Built output
│   │
│   └── artx-website/             # Public marketing website (Astro)
│       ├── artx.config.yaml      # Website's own token config
│       ├── tokens/               # Website's design tokens
│       │   ├── typography.yaml
│       │   ├── scales.yaml
│       │   └── breakpoints.yaml
│       └── src/
│           ├── config/           # Site configuration
│           │   ├── navigation.ts # Sidebar & header nav
│           │   └── site.ts       # Site metadata
│           ├── components/
│           │   ├── Logo.astro
│           │   ├── Header.astro
│           │   ├── Sidebar.astro
│           │   ├── Footer.astro
│           │   ├── ThemeToggle.astro
│           │   ├── Callout.astro
│           │   ├── TableOfContents.astro
│           │   └── TypographyShowcase.astro
│           ├── layouts/
│           │   ├── Base.astro
│           │   ├── DocsLayout.astro      # Sidebar + main
│           │   ├── DocsWideLayout.astro  # Sidebar + main + aside
│           │   └── LandingLayout.astro   # Full-width
│           ├── pages/
│           │   ├── index.astro           # Landing page
│           │   ├── get-started.astro
│           │   ├── schemas.astro
│           │   ├── cli/index.astro
│           │   └── foundation/
│           │       ├── index.astro
│           │       └── typography.astro
│           └── styles/
│               └── global.css            # Theme variables
│
├── docs/                         # Internal developer docs
├── examples/                     # Example integrations (planned)
├── templates/                    # Starter templates
│   ├── default/                  # Full setup (5 tokens)
│   └── minimal/                  # Lightweight (2 tokens)
├── schemas/                      # JSON schemas
│
├── .github/workflows/
│   ├── ci.yml                    # Test + build on push/PR
│   └── release.yml               # Publish on tag (v*)
│
├── .husky/                       # Git hooks
│   ├── pre-commit                # Runs lint-staged
│   └── commit-msg                # Runs commitlint
│
├── .editorconfig
├── .npmrc
├── biome.json
├── commitlint.config.js          # Conventional commits config
├── pnpm-workspace.yaml
└── package.json
```

---

## Tech Stack

| Area | Technology |
|------|------------|
| Monorepo | pnpm workspaces |
| CLI | Rust (clap, serde, anyhow, thiserror) |
| Scaffolder | TypeScript (@clack/prompts, handlebars) |
| Website | Astro (static) |
| Linting | Biome |
| Pre-commit | husky + lint-staged + commitlint |
| CI/CD | GitHub Actions |
| Registry | GitHub Packages |

---

## Publishing

Packages are published to **GitHub Packages** (not npm):

| Package | Registry | Current Version |
|---------|----------|-----------------|
| `@raynd/artx-cli` | `npm.pkg.github.com` | `0.1.6` |
| `@raynd/artx-create` | `npm.pkg.github.com` | `0.1.6` |

### Consuming Packages

Users need a `.npmrc` file with GitHub Packages auth:

```
@raynd:registry=https://npm.pkg.github.com
//npm.pkg.github.com/:_authToken=<PAT_WITH_READ_PACKAGES_SCOPE>
```

### User Workflow

```sh
# Create .npmrc with auth token first
cd my-project
pnpm dlx @raynd/artx-create    # Interactive scaffolding
cd my-design-system
pnpm install                   # Installs @raynd/artx-cli (downloads binary)
# Fill in token values in tokens/*.yaml
pnpm build                     # Runs artx build → generates CSS/SCSS/JS
```

### artx-create Usage

```sh
# Interactive (requires TTY)
pnpm dlx @raynd/artx-create

# Non-interactive (works in CI)
pnpm dlx @raynd/artx-create my-project --template default --prefix ds
pnpm dlx @raynd/artx-create my-project -t minimal -p acme

# Help
pnpm dlx @raynd/artx-create --help
```

### Creating a Release

```sh
# Bump version in both package.json files
# packages/artx-cli/package.json
# packages/artx-create/package.json

# Commit and tag
git add -A
git commit -m "chore: bump version to 0.1.8"
git tag v0.1.8
git push && git push --tags
```

This triggers the release workflow which:
1. Builds binaries for all platforms (darwin-x64, darwin-arm64, linux-x64, linux-arm64, windows-x64)
2. Attaches them to the GitHub Release
3. Publishes `@raynd/artx-cli` and `@raynd/artx-create` to GitHub Packages

---

## Website

The Artx website (`packages/artx-website/`) is a marketing and documentation site built with Astro.

### Landing Page

The landing page (`/`) features:
- **Clean centered hero** with headline "Build your design system"
- **Gradient accent** on key text (purple-pink: #6366f1 → #8b5cf6 → #d946ef)
- **Subtle background gradient** at bottom
- **Compact layout** (70vh hero height)
- **Features section** with 4 card grid
- **Architecture diagram** (SVG with Source → Domain → Renderers flow)
- **Code showcase** with tabs (YAML, CSS, SCSS, JS)
- **CTA section**

### Features

- **Dark/Light Mode**: Toggle with localStorage persistence, defaults to light
- **Layout Variants**:
  - `DocsLayout` — Sidebar + main content
  - `DocsWideLayout` — Sidebar + main + aside (TOC)
  - `LandingLayout` — Full-width for home page
- **Config-Driven Navigation**: Defined in `src/config/navigation.ts`
- **Dogfooding**: Website has its own `artx.config.yaml` and `tokens/` directory

### Header

The header is **transparent by default** on the landing page (no border). It gets a background + border when scrolled (via `.scrolled` class, though scroll detection JS not yet implemented).

### Footer

Multi-column footer with:
- Logo + tagline
- Product links (Get Started, CLI, Schemas)
- Foundation links
- Resources (GitHub, Issues, DTCG Spec)
- Copyright + social links

### Theme System

```css
/* Light theme (default) */
:root {
  --color-bg: #ffffff;
  --color-text: #111827;
  --color-accent: #2563eb;
}

/* Dark theme */
[data-theme="dark"] {
  --color-bg: #0a0a0a;
  --color-text: #fafafa;
  --color-accent: #3b82f6;
}
```

Theme is set via `data-theme` attribute on `<html>`. Default is `light`.

### Pages

| Route | Description |
|-------|-------------|
| `/` | Landing page with hero |
| `/get-started` | Quick start guide |
| `/foundation` | Foundation overview |
| `/foundation/typography` | Typography documentation with live showcase |
| `/cli` | CLI reference |
| `/schemas` | DTCG specification |

### Components

| Component | Purpose |
|-----------|---------|
| `Logo.astro` | Gradient wordmark logo |
| `Header.astro` | Sticky header with nav and theme toggle |
| `Sidebar.astro` | Config-driven sidebar navigation |
| `Footer.astro` | Site footer |
| `ThemeToggle.astro` | Dark/light mode toggle |
| `TableOfContents.astro` | Dynamic TOC from h2 headings |
| `TypographyShowcase.astro` | Live typography scale preview |
| `Callout.astro` | Info/warning/tip boxes |

### Navigation Config

```typescript
// src/config/navigation.ts
export const navigation: NavEntry[] = [
  { items: [
    { title: 'Overview', href: '/' },
    { title: 'Get Started', href: '/get-started' },
  ]},
  { divider: true },
  { title: 'Foundation', items: [
    { title: 'Typography', href: '/foundation/typography' },
    { title: 'Colors', href: '/foundation/colors', status: 'planned' },
  ]},
  // ...
];
```

---

## Scripts

```sh
# Development
pnpm cli <args>           # Run CLI via cargo (dev mode)
pnpm dev:website          # Website dev server (port 4321)

# Build
pnpm build                # Build all packages
pnpm build:cli            # Build Rust CLI (release)
pnpm build:create         # Build scaffolder
pnpm build:website        # Build website

# Test & Quality
pnpm test                 # Run all tests
pnpm test:cli             # Run Rust tests (16 tests)
pnpm lint                 # Lint with Biome
pnpm lint:fix             # Lint and auto-fix
pnpm format               # Format code
pnpm sort-pkg             # Sort package.json files

# Cleanup
pnpm clean                # Remove build artifacts
```

---

## Architecture

Hexagonal architecture (ports & adapters):

```
┌─────────────────┐     ┌───────────────────┐     ┌──────────────────┐
│  Source Adapter │────▶│      Domain       │────▶│ Renderer Adapter │
│  (YAML/Figma)   │     │  (Pure Logic)     │     │ (CSS/SCSS/JS)    │
└─────────────────┘     └───────────────────┘     └──────────────────┘
```

- **Domain** (`artx-core`): Pure computation, no I/O
- **Source Ports**: `TokenSource` trait
- **Renderer Ports**: `TokenRenderer` trait

### Crate Structure

| Crate | Purpose |
|-------|---------|
| `artx-core` | Domain models, computation, naming (no I/O) |
| `artx-source-yaml` | YAML source adapter |
| `artx-render-css` | CSS custom properties renderer |
| `artx-render-scss` | SCSS variables renderer |
| `artx-render-js` | ES modules renderer |
| `artx-render-json` | JSON renderer |
| `artx-cli` | CLI entry point, wires adapters |

---

## CLI Commands

### `artx init [DIRECTORY]`

| Flag | Description |
|------|-------------|
| `--template <name>` | Template: `default`, `minimal` |
| `--prefix <prefix>` | Token prefix (default: `ds`) |
| `--force` | Overwrite existing files |
| `--quiet` | Suppress output |

### `artx build [DOMAIN]`

| Flag | Description |
|------|-------------|
| `--format <fmt>` | Override: `css`, `scss`, `js`, `json` |
| `--dry-run` | Preview without writing |
| `--quiet` | Suppress messages |

### `artx validate [DOMAIN]`

| Flag | Description |
|------|-------------|
| `--quiet` | Suppress messages |

### `artx clean [DOMAIN]`

| Flag | Description |
|------|-------------|
| `--quiet` | Suppress messages |

---

## Configuration

### `artx.config.yaml`

```yaml
settings:
  prefix: "ds"

domains:
  typography:
    source:
      type: yaml
      config: ./tokens/typography.yaml
      scales: ./tokens/scales.yaml
      breakpoints: ./tokens/breakpoints.yaml
    output:
      directory: ./build/typography
      filename: tokens
      formats: [css, scss, js, json]
    naming:
      static: "{prefix}-type-{name}-{property}-{viewport}"
      working: "{prefix}-type-{name}-{property}"
    subject: type
```

---

## DTCG Token Format

Tokens follow the [W3C Design Tokens Community Group](https://www.designtokens.org/) specification.

### Typography

```yaml
typography:
  body:
    $type: typography
    $description: "Base body text"
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 400
    $extensions:
      ds:
        group: body
        step: 0
        responsive:
          sm: 1
          md: 1.067
        lineHeight:
          sm: 1.6
```

### Scale

```yaml
scale:
  major-third:
    $type: number
    $value: 1.250
```

### Breakpoint

```yaml
breakpoint:
  sm:
    $type: dimension
    $value: { value: 640, unit: px }
```

---

## Typography Computation

```
fontSize[viewport] = base × scale^step × responsive[viewport]
```

| Variable | Description | Example |
|----------|-------------|---------|
| base | Step 0 font size | `1rem` |
| scale | Modular ratio | `1.25` |
| step | Scale position | `2` (heading) |
| responsive | Viewport multiplier | `1.3` |

**Example:** `1rem × 1.25² × 1.3 = 2.03rem`

---

## Modular Scales

| Scale | Ratio | Use Case |
|-------|-------|----------|
| Minor Second | 1.067 | Subtle, dense UI |
| Major Second | 1.125 | Body-heavy layouts |
| Minor Third | 1.200 | Balanced, versatile |
| Major Third | 1.250 | Classic typographic ratio |
| Perfect Fourth | 1.333 | Editorial, strong contrast |
| Augmented Fourth | 1.414 | Dramatic (√2) |
| Perfect Fifth | 1.500 | Bold contrast |
| Golden Ratio | 1.618 | Classical proportions (φ) |

---

## Pre-commit Hooks

The project uses **husky** + **lint-staged** + **commitlint**:

- **lint-staged**: Runs Biome on staged `.ts`, `.js`, `.json` files
- **commitlint**: Enforces [Conventional Commits](https://www.conventionalcommits.org/)

### Commit Message Format

```
<type>: <description>

# Examples:
feat: add color domain support
fix: correct viewport cascade order
ci: update GitHub Actions to Node.js 24
docs: update installation instructions
```

Valid types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`

---

## CI/CD

### `ci.yml` — On push/PR to main

1. **test-rust**: Run `cargo test --all`
2. **test-typescript**: Build `artx-create`, run lint

### `release.yml` — On tag `v*`

1. Build all platform binaries (macOS x64/arm64, Linux x64/arm64, Windows x64)
2. Package as `.tar.gz` (Unix) or `.zip` (Windows)
3. Create GitHub release with binaries
4. Publish `@raynd/artx-cli` to GitHub Packages
5. Publish `@raynd/artx-create` to GitHub Packages

### GitHub Actions Versions (Node.js 24 compatible)

- `actions/checkout@v5`
- `actions/setup-node@v5`
- `actions/cache@v5`
- `actions/upload-artifact@v6`
- `actions/download-artifact@v7`
- `pnpm/action-setup@v6`
- `softprops/action-gh-release@v3`

---

## Code Conventions

### Rust

- Domain code has no I/O or serde
- Adapters implement port traits
- Use `anyhow` for CLI errors, `thiserror` for domain errors
- 4-space indentation (see `.editorconfig`)

### TypeScript/Astro

- Strict mode enabled
- ES modules
- 2-space indentation

### Biome Config

- Single quotes, semicolons, trailing commas
- Line width: 100
- Ignores: `node_modules`, `dist`, `target`, `.astro`

---

## Current Status

### ✅ Complete

- Hexagonal architecture (Rust)
- Typography domain with modular scales
- Responsive multipliers per viewport
- Mobile-first cascade
- Renderers: CSS, SCSS, JS, JSON
- Multi-domain config format
- CLI: init, build, validate, clean
- DTCG-compliant YAML format (W3C Design Tokens Community Group spec 2025.10)
- JSON schemas for config validation
- Starter templates (default, minimal)
- Scaffolder (artx-create) with:
  - Interactive mode (requires TTY)
  - Non-interactive mode: `artx-create my-project --template default --prefix ds`
  - CLI flags: `-t/--template`, `-p/--prefix`, `-h/--help`, `-v/--version`
  - Graceful TTY detection with helpful error messages
- Website with:
  - Landing page (centered hero, features, architecture, code tabs, CTA)
  - Layout system (3 variants)
  - Dark/light mode toggle
  - Transparent header on landing
  - Multi-column footer
  - Config-driven navigation
  - Typography showcase
  - Gradient wordmark logo (placeholder)
- CI/CD (GitHub Actions) - all Node.js 24 compatible
- Release workflow with proper binary artifact attachment
- Pre-commit hooks (husky + lint-staged + commitlint)
- GitHub Packages publishing (v0.1.7)
- Starlight developer documentation (33 pages)
  - Architecture, API, CLI, Token Format, Adapters, Contributing
  - Rust Guide for Beginners (Option/Result, HashMap, traits, serde, error handling)
  - Domain Errors documentation
  - YAML Models documentation (all serde structs explained)
  - CLI Internals documentation
  - Links to Rust docs and W3C DTCG spec
- Code audit complete:
  - No inline comments (doc comments only)
  - All lint issues fixed
  - Stale files removed (guides/example.md, reference/example.md, package-lock.json)
  - READMEs updated with correct package names
- Playground repo tested:
  - End-to-end workflow verified (manually scaffolded project)
  - `pnpm build` generates CSS/SCSS/JS/JSON correctly
  - `pnpm validate` and `pnpm clean` work
  - Pushed to `git@github.com:raynd/artx-playground.git`

### 🚧 Next Steps

1. **Create release v0.1.8** to trigger fixed release workflow:
   ```sh
   git tag v0.1.8
   git push origin v0.1.8
   ```
   This will attach prebuilt binaries to the GitHub Release.

2. **Test full user workflow** in real terminal:
   ```sh
   cd artx-playground
   pnpm dlx @raynd/artx-create my-tokens --template default --prefix acme
   cd my-tokens
   pnpm install  # Should download binary via postinstall
   pnpm build    # Should generate tokens
   ```

3. **Create examples**: React, Tailwind, minimal integrations

4. **Logo redesign**:
   - Current: Simple CSS gradient text using Inter Bold
   - Needs: Professional typographical logo with gradient
   - Use design tool (Figma, Illustrator) or commission designer
   - Component: `packages/artx-website/src/components/Logo.astro`

### 🔮 Planned

- Colors domain (`$type: color`)
- Spacing domain (`$type: dimension`)
- Figma API source adapter
- Watch mode (`artx build --watch`)
- Deploy docs site (GitHub Pages or Vercel)

---

## Pitfalls

1. **postinstall 404**: The npm postinstall tries to download pre-built binaries. In monorepo dev, it skips automatically (detects `pnpm-workspace.yaml`). For end users, binaries must exist on GitHub releases.

2. **pnpm build approval**: Run `pnpm approve-builds` if prompted about ignored scripts for biome, esbuild, sharp.

3. **Rust indent**: `.editorconfig` sets 4 spaces for `*.rs` (Rust convention).

4. **Theme default**: Website defaults to light mode. Dark mode is opt-in via toggle.

5. **Astro curly braces**: In `.astro` files, escape `{` and `}` in code examples as `{'{'}` and `{'}'}` to avoid JSX parsing errors.

6. **SVG in Astro**: CSS variables don't work directly in SVG `fill`/`stroke` attributes. Use CSS classes with hardcoded colors, then override in `[data-theme="dark"]` selectors.

7. **TTY required for artx-create**: Running `pnpm dlx @raynd/artx-create` in a piped/non-interactive terminal fails with `ERR_TTY_INIT_FAILED`. Must run in real terminal.

8. **GitHub Packages auth**: Even for reading packages, users need a PAT with `read:packages` scope in `.npmrc`.

9. **Conventional commits**: Commitlint enforces prefixes like `feat:`, `fix:`, `ci:`, `docs:`. Non-conforming commits are rejected by pre-commit hook.

10. **Version bumping**: When making releases, bump versions in both `packages/artx-cli/package.json` and `packages/artx-create/package.json`.

---

## Repositories

**Main repo:** `git@github.com:raynd/artx.git`

**Playground repo:** `git@github.com:raynd/artx-playground.git` (for testing package consumption)

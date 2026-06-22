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

0. **Create `@artx/typography-scale-major-third` package** (Phase 1 of typography scale presets)

   **Goal:** Create the first individually importable typography scale preset as proof-of-concept. Each modular scale (major-third, minor-third, etc.) becomes its own npm package so users can `npm install @artx/typography-scale-major-third` and reference it in their config.

   **Location:** `packages/artx-typography/scales/major-third/`

   **Design Decisions:**
   - JSON is the DTCG canonical exchange format (what other tools expect)
   - YAML is the authoring/internal format (human readability)
   - Each scale is its own npm package (granular imports, clear versioning)
   - Package naming: `@artx/typography-scale-{name}` (scoped, domain-grouped)

   **Files to create:**

   **a) `packages/artx-typography/scales/major-third/package.json`**
   ```json
   {
     "name": "@artx/typography-scale-major-third",
     "version": "0.1.0",
     "description": "Major Third (1.250) — Classic typographic modular scale ratio for the Artx design token system",
     "type": "module",
     "main": "./index.js",
     "types": "./index.d.ts",
     "exports": {
       ".": {
         "types": "./index.d.ts",
         "import": "./index.js"
       },
       "./tokens.json": "./tokens.json",
       "./tokens.yaml": "./tokens.yaml"
     },
     "files": [
       "index.js",
       "index.d.ts",
       "tokens.json",
       "tokens.yaml"
     ],
     "keywords": [
       "design-tokens",
       "dtcg",
       "typography",
       "modular-scale",
       "major-third",
       "artx"
     ],
     "license": "MIT",
     "repository": {
       "type": "git",
       "url": "git+https://github.com/raynd/artx.git",
       "directory": "packages/artx-typography/scales/major-third"
     },
     "publishConfig": {
       "access": "public"
     }
   }
   ```

   **b) `packages/artx-typography/scales/major-third/tokens.json`** (DTCG canonical)
   ```json
   {
     "$schema": "../../../../../../schemas/scales.schema.json",
     "$type": "number",
     "$description": "Major Third (1.250) — Classic typographic modular scale ratio",
     "scale": {
       "major-third": {
         "$type": "number",
         "$value": 1.25,
         "$description": "Classic typographic ratio — balanced contrast suitable for most designs"
       }
     }
   }
   ```

   **c) `packages/artx-typography/scales/major-third/tokens.yaml`** (human-friendly mirror)
   ```yaml
   # Major Third Scale Preset
   # DTCG-compliant: https://www.designtokens.org/tr/2025.10/format/

   $type: number
   $description: "Major Third (1.250) — Classic typographic modular scale ratio"

   scale:
     major-third:
       $type: number
       $value: 1.250
       $description: "Classic typographic ratio — balanced contrast suitable for most designs"
   ```

   **d) `packages/artx-typography/scales/major-third/index.js`**
   ```js
   /**
    * Major Third modular scale preset.
    *
    * @example
    * import { scale, ratio, name } from "@artx/typography-scale-major-third";
    * console.log(ratio); // 1.25
    */

   export const name = "major-third";
   export const ratio = 1.25;
   export const description =
     "Classic typographic ratio — balanced contrast suitable for most designs";

   export const scale = {
     name,
     ratio,
     description,
   };

   export default scale;
   ```

   **e) `packages/artx-typography/scales/major-third/index.d.ts`**
   ```ts
   /** Scale preset name identifier */
   export declare const name: "major-third";

   /** The modular scale ratio value */
   export declare const ratio: 1.25;

   /** Human-readable description of the scale */
   export declare const description: string;

   /** Complete scale preset object */
   export declare const scale: {
     readonly name: "major-third";
     readonly ratio: 1.25;
     readonly description: string;
   };

   export default scale;
   ```

   **f) `packages/artx-typography/scales/major-third/README.md`**

   Include: install instructions, JS/TS usage, DTCG JSON import, artx config reference, scale details table, size progression table (steps -2 to 5 with base=1rem).

   **Workspace registration — update `pnpm-workspace.yaml`:**
   ```yaml
   packages:
     - "packages/artx-cli"
     - "packages/artx-create"
     - "packages/artx-website"
     - "packages/artx-typography/scales/*"
     - "docs"
   ```

   **Verification:**
   1. `pnpm install` from repo root (package recognized in workspace)
   2. `node -e "import s from './packages/artx-typography/scales/major-third/index.js'; console.log(s);"` → prints scale object
   3. `pnpm biome check artx/typography/scales/major-third/` → passes

   **Acceptance criteria:**
   - All 6 files created at correct path
   - `pnpm-workspace.yaml` updated
   - `pnpm install` succeeds
   - JS export works
   - `tokens.json` is valid JSON matching scales schema structure
   - Biome linting passes

   **Status: ✅ DONE**

---

1. **Generate remaining 7 scale preset packages** (Phase 4)

   **Goal:** Create all remaining typography scale packages following the exact same pattern as `packages/artx-typography/scales/major-third/` (which is already complete and working).

   **Reference implementation:** `packages/artx-typography/scales/major-third/` — copy this pattern exactly for each scale.

   **Scales to create:**

   | Directory name | Package name | Ratio | Description |
   |---------------|--------------|-------|-------------|
   | `minor-second` | `@artx/typography-scale-minor-second` | 1.067 | Subtle, nearly imperceptible progression |
   | `major-second` | `@artx/typography-scale-major-second` | 1.125 | Gentle progression, good for body-heavy layouts |
   | `minor-third` | `@artx/typography-scale-minor-third` | 1.200 | Balanced, versatile for most designs |
   | `perfect-fourth` | `@artx/typography-scale-perfect-fourth` | 1.333 | Strong contrast, good for editorial |
   | `augmented-fourth` | `@artx/typography-scale-augmented-fourth` | 1.414 | Dramatic, mathematical (√2) |
   | `perfect-fifth` | `@artx/typography-scale-perfect-fifth` | 1.500 | Bold contrast, expressive headlines |
   | `golden-ratio` | `@artx/typography-scale-golden-ratio` | 1.618 | Classical proportions (φ) |

   **For each scale, create these 6 files** at `packages/artx-typography/scales/{name}/`:

   **a) `package.json`** — follow this template (replace placeholders):
   ```json
   {
     "name": "@artx/typography-scale-{name}",
     "version": "0.1.0",
     "description": "{Display Name} ({ratio}) — {description} for the Artx design token system",
     "type": "module",
     "main": "./index.js",
     "types": "./index.d.ts",
     "exports": {
       ".": {
         "types": "./index.d.ts",
         "import": "./index.js"
       },
       "./tokens.json": "./tokens.json",
       "./tokens.yaml": "./tokens.yaml"
     },
     "files": ["index.js", "index.d.ts", "tokens.json", "tokens.yaml"],
     "keywords": ["design-tokens", "dtcg", "typography", "modular-scale", "{name}", "artx"],
     "license": "MIT",
     "repository": {
       "type": "git",
       "url": "git+https://github.com/raynd/artx.git",
       "directory": "packages/artx-typography/scales/{name}"
     },
     "publishConfig": {
       "access": "public"
     }
   }
   ```

   **b) `tokens.json`** — DTCG canonical format:
   ```json
   {
     "$schema": "../../../../schemas/scales.schema.json",
     "$type": "number",
     "$description": "{Display Name} ({ratio}) — {description}",
     "scale": {
       "{name}": {
         "$type": "number",
         "$value": {ratio},
         "$description": "{description}"
       }
     }
   }
   ```

   **c) `tokens.yaml`** — human-friendly mirror:
   ```yaml
   # {Display Name} Scale Preset
   # DTCG-compliant: https://www.designtokens.org/tr/2025.10/format/

   $type: number
   $description: "{Display Name} ({ratio}) — {description}"

   scale:
     {name}:
       $type: number
       $value: {ratio}
       $description: "{description}"
   ```

   **d) `index.js`** — JS export:
   ```js
   /**
    * {Display Name} modular scale preset.
    *
    * @example
    * import { scale, ratio, name } from '@artx/typography-scale-{name}';
    * console.log(ratio); // {ratio}
    */

   export const name = '{name}';
   export const ratio = {ratio};
   export const description =
     '{description}';

   export const scale = {
     name,
     ratio,
     description,
   };

   export default scale;
   ```

   **e) `index.d.ts`** — TypeScript declarations:
   ```ts
   /** Scale preset name identifier */
   export declare const name: '{name}';

   /** The modular scale ratio value */
   export declare const ratio: {ratio};

   /** Human-readable description of the scale */
   export declare const description: string;

   /** Complete scale preset object */
   export declare const scale: {
     readonly name: '{name}';
     readonly ratio: {ratio};
     readonly description: string;
   };

   export default scale;
   ```

   **f) `README.md`** — Documentation with:
   - Title: `# @artx/typography-scale-{name}`
   - Tagline quote with ratio and description
   - Install: `npm install @artx/typography-scale-{name}`
   - Usage examples (JS import, JSON import, artx config YAML reference)
   - Scale details table (name, ratio, musical interval, step progression)
   - Size progression table (steps -2 to 5 with base=1rem, computed as `1 × ratio^step`)

   **Display names** (for titles/descriptions):

   | name | Display Name |
   |------|-------------|
   | minor-second | Minor Second |
   | major-second | Major Second |
   | minor-third | Minor Third |
   | perfect-fourth | Perfect Fourth |
   | augmented-fourth | Augmented Fourth |
   | perfect-fifth | Perfect Fifth |
   | golden-ratio | Golden Ratio |

   **No workspace changes needed** — `pnpm-workspace.yaml` already has `"packages/artx-typography/scales/*"` glob.

   **Verification:**
   1. `pnpm install` from repo root — all 8 packages (including existing major-third) recognized
   2. For each package: `node -e "import s from './packages/artx-typography/scales/{name}/index.js'; console.log(s);"` prints correct data
   3. `pnpm biome check packages/artx-typography/scales/` — all pass

   **Acceptance criteria:**
   - 7 new directories created, each with 6 files
   - All ratios are correct (match the table above)
   - `pnpm install` succeeds
   - All JS exports work
   - All `tokens.json` files are valid JSON
   - Biome linting passes for all packages

---

## ✅ Completed (v0.1.8)

### 1. **7 Modular Scale Preset Packages** ✓

Created complete scale preset packages in `packages/artx-typography/scales/`:

| Scale | Ratio | Package | Status |
|-------|-------|---------|--------|
| Minor Second | 1.067 | `@artx/typography-scale-minor-second` | ✓ Published |
| Major Second | 1.125 | `@artx/typography-scale-major-second` | ✓ Published |
| Minor Third | 1.2 | `@artx/typography-scale-minor-third` | ✓ Published |
| **Major Third** | **1.25** | **`@artx/typography-scale-major-third`** | **✓ Existing** |
| Perfect Fourth | 1.333 | `@artx/typography-scale-perfect-fourth` | ✓ Published |
| Augmented Fourth | 1.414 | `@artx/typography-scale-augmented-fourth` | ✓ Published |
| Perfect Fifth | 1.5 | `@artx/typography-scale-perfect-fifth` | ✓ Published |
| Golden Ratio | 1.618 | `@artx/typography-scale-golden-ratio` | ✓ Published |

**Each package includes:** package.json, index.js, index.d.ts, tokens.json, tokens.yaml, README.md

**Verification:** ✓ All 8 packages recognized (13 workspace projects total), JS exports work, JSON valid, Biome passes

---

### 2. **Integration Examples** ✓

#### a) **Minimal Example** (`examples/minimal/`)
- Vanilla HTML, CSS, design tokens
- Simplest possible Artx integration
- Static site / learning / documentation

#### b) **React Example** (`examples/react/`)
- React 18 + TypeScript + Vite
- Component library with Heading, Body, Caption components
- Modern framework integration pattern
- TypeScript throughout, Biome-compliant

Both include complete token definitions, demo pages, and README documentation.

---

### 3. **Logo Redesign** ✓

**Component:** `packages/artx-website/src/components/Logo.astro`

Professional typographical logo replacing simple CSS gradient text:
- **Mark:** Geometric "A" with triangle (hierarchy), bar (harmony), dots (scale steps)
- **Wordmark:** "artx" in Inter Bold
- **Gradient:** Purple-pink (6366f1 → 8b5cf6 → d946ef)
- **Sizing:** Responsive variants (sm, md, lg)
- **Flexibility:** Optional mark display (`showMark` prop)

Status: Website builds successfully

---

### 4. **Release v0.1.8** ✓

- Bumped `@raynd/artx-cli` and `@raynd/artx-create` to v0.1.8
- Created and pushed git tag `v0.1.8`
- GitHub Actions triggered to:
  - Build prebuilt binaries (macOS x64/arm64, Linux x64/arm64, Windows x64)
  - Create GitHub Release with binaries
  - Publish packages to GitHub Packages

---

### 5. **Testing & Linting** ✓

Fixed React example linting issues:
- ✓ CSS syntax (no SCSS nesting)
- ✓ Import sorting
- ✓ TypeScript type imports
- ✓ Removed `any` types

All examples now pass Biome checks.

---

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

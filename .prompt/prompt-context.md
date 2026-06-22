# Prompt Context — Artx

> **Purpose:** Core reference for any AI assistant working on this project.
> **Version:** 0.2.0 (DTCG-first pipeline complete)
> **Status:** ✅ Production ready — all refactoring phases complete
> **Last updated:** 2026-06-22

**Related files:**
- [architecture.md](./architecture.md) — Current crate structure, domain model, ports & adapters
- [architecture-refactor.md](./architecture-refactor.md) — Remaining migration steps (old pipeline removal, cleanup)
- [roadmap.md](./roadmap.md) — Version history, planned features

---

## Quick Start

```sh
pnpm install              # Install dependencies
pnpm test:cli             # Run Rust tests (40 pass)
pnpm cli --help           # Run CLI via cargo (dev mode)
pnpm dev:website          # Run website locally
pnpm lint                 # Biome check (87 files)
```

---

## Overview

**Artx** is a design token compiler aligned to the [W3C DTCG specification (2025.10)](https://www.designtokens.org/tr/2025.10/format/). It compiles design tokens from JSON or YAML into CSS, SCSS, JavaScript, and JSON output.

**Key Distinction:** Artx is a **tool to build design systems** (like Style Dictionary), not a design system itself. It's framework-agnostic and platform-agnostic.

**Design Principles:**
- **DTCG-first** — The canonical interchange format is JSON per the W3C spec
- **YAML for authoring** — YAML is supported as a human/AI-friendly authoring format
- **Hexagonal architecture** — Pure domain logic, adapters for I/O
- **Single CLI** — One tool: `build`, `validate`, `convert`, `init`, `clean`

---

## Project Structure

```
artx/
├── packages/
│   ├── artx-cli/                 # Rust CLI (@raynd/artx-cli)
│   │   ├── Cargo.toml            # Workspace: 9 crates
│   │   ├── package.json          # npm wrapper
│   │   ├── scripts/postinstall.js
│   │   └── crates/
│   │       ├── artx-core/        # Domain: DTCG model, resolver, naming, ports
│   │       ├── artx-parser/      # JSON + YAML → ResolvedTokenBatch
│   │       ├── artx-generate/    # Scale computation (separate from compiler)
│   │       ├── artx-source-yaml/ # ⚠️ Legacy YAML adapter (to be removed)
│   │       ├── artx-render-css/  # CSS renderer (generic TokenBatch)
│   │       ├── artx-render-scss/ # SCSS renderer
│   │       ├── artx-render-js/   # JS renderer
│   │       ├── artx-render-json/ # JSON renderer
│   │       └── artx-cli/         # CLI entry point
│   │
│   ├── artx-create/              # Scaffolder (@raynd/artx-create)
│   │   └── src/                  # TypeScript source
│   │
│   ├── artx-typography/scales/   # 8 modular scale preset packages
│   │   ├── major-third/          # @artx/typography-scale-major-third (1.250)
│   │   ├── minor-third/          # @artx/typography-scale-minor-third (1.200)
│   │   ├── minor-second/         # 1.067
│   │   ├── major-second/         # 1.125
│   │   ├── perfect-fourth/       # 1.333
│   │   ├── augmented-fourth/     # 1.414
│   │   ├── perfect-fifth/        # 1.500
│   │   └── golden-ratio/         # 1.618
│   │
│   └── artx-website/             # Marketing + docs website (Astro)
│       ├── artx.config.yaml      # Dogfoods own tokens
│       └── tokens/
│
├── examples/
│   ├── minimal/                  # Vanilla HTML + CSS
│   └── react/                    # React 18 + TypeScript + Vite
│
├── templates/
│   ├── default/                  # Full starter (5 tokens)
│   └── minimal/                  # Lightweight starter (2 tokens)
│
├── schemas/                      # JSON schemas for config validation
├── docs/                         # Starlight developer docs (33 pages)
│
├── .github/workflows/
│   ├── ci.yml                    # Test + lint on push/PR
│   └── release.yml               # Build + publish on tag (v*)
│
├── biome.json                    # Linting + formatting config
├── pnpm-workspace.yaml           # 13 workspace packages
└── package.json
```

---

## Tech Stack

| Area | Technology |
|------|------------|
| Monorepo | pnpm workspaces |
| CLI | Rust (clap, serde, anyhow, thiserror) |
| Token format | W3C DTCG 2025.10 (JSON canonical, YAML authoring) |
| Scaffolder | TypeScript (@clack/prompts, handlebars) |
| Website | Astro (static) |
| Linting | Biome (single quotes, semicolons, trailing commas, line width 100) |
| Pre-commit | husky + lint-staged + commitlint |
| CI/CD | GitHub Actions |
| Registry | GitHub Packages (npm.pkg.github.com) |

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
pnpm test:cli             # Run Rust tests (40 tests across 9 crates)
pnpm lint                 # Lint with Biome
pnpm lint:fix             # Lint and auto-fix

# Cleanup
pnpm clean                # Remove build artifacts
```

---

## CLI Commands

### `artx build [DOMAIN]`

Compiles tokens from source files (JSON or YAML) into output formats.

| Flag | Description |
|------|-------------|
| `--format <fmt>` | Override output: `css`, `scss`, `js`, `json` |
| `--dry-run` | Preview without writing |
| `--quiet` | Suppress messages |

### `artx validate [DOMAIN]`

Validates token source files against the DTCG spec.

### `artx generate [DOMAIN]`

Generates DTCG token files from scale/preset configuration.

| Flag | Description |
|------|-------------|
| `--format <fmt>` | Output format: `json`, `yaml` (default: yaml) |
| `--stdout` | Print to stdout instead of file |

### `artx convert <input> [output]`

Converts between token formats (JSON↔YAML).

| Flag | Description |
|------|-------------|
| `--format <fmt>` | Target format: `json`, `yaml` (auto-detected from extension) |
| `--stdout` | Print to stdout instead of file |

### `artx init [DIRECTORY]`

Scaffolds a new project from templates.

| Flag | Description |
|------|-------------|
| `--template <name>` | Template: `default`, `minimal` |
| `--prefix <prefix>` | Token prefix (default: `ds`) |
| `--force` | Overwrite existing files |

### `artx clean [DOMAIN]`

Removes build output directories.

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

> **Note:** The config format above is the CURRENT working format. A planned update will add an optional `generate:` section and change `source.type` to `file` (auto-detecting JSON/YAML). See `architecture-refactor.md` for details.

---

## DTCG Token Format

Tokens follow the [W3C DTCG spec (2025.10)](https://www.designtokens.org/tr/2025.10/format/). Files can be `.tokens.json` (canonical) or `.tokens.yaml` (authoring convenience).

### Token Types (from spec)

| Type | `$type` | Use |
|------|---------|-----|
| Color | `"color"` | `{ colorSpace, components[], alpha?, hex? }` |
| Dimension | `"dimension"` | `{ value, unit: "px"\|"rem" }` |
| Font Family | `"fontFamily"` | `string` or `string[]` |
| Font Weight | `"fontWeight"` | `number [1-1000]` or named |
| Number | `"number"` | Numeric value (scales, ratios) |
| Duration | `"duration"` | `{ value, unit: "ms" }` |
| Cubic Bézier | `"cubicBezier"` | `[x1, y1, x2, y2]` |
| Typography | `"typography"` | Composite: fontFamily, fontSize, fontWeight, letterSpacing, lineHeight |
| Shadow | `"shadow"` | Composite: color, offsetX, offsetY, blur, spread |
| Border | `"border"` | Composite: color, width, style |

### Example Token File

```yaml
# tokens/colors.tokens.yaml — DTCG-compliant
colors:
  $type: color
  brand:
    primary:
      $value:
        colorSpace: srgb
        components: [0.388, 0.400, 0.945]
        hex: "#6366f1"
      $description: "Primary brand color"
    secondary:
      $value: "{colors.brand.primary}"  # Alias reference
```

### Artx Extensions (for responsive computation)

Responsive behavior is expressed via the standard `$extensions` mechanism:

```yaml
typography:
  $type: typography
  body:
    $value:
      fontFamily: "{font.family.sans}"
      fontSize: { value: 1, unit: rem }
      fontWeight: 400
      lineHeight: 1.6
    $extensions:
      artx:
        group: body
        step: 0
        responsive:
          sm: 1.0
          md: 1.067
          lg: 1.15
```

---

## Publishing & Distribution

Packages published to **GitHub Packages** (not npm public):

| Package | Current Version |
|---------|-----------------|
| `@raynd/artx-cli` | `0.1.8` |
| `@raynd/artx-create` | `0.1.8` |
| `@artx/typography-scale-*` (8 packages) | `0.1.0` |

### User Workflow

```sh
# 1. Auth (.npmrc required)
@raynd:registry=https://npm.pkg.github.com
//npm.pkg.github.com/:_authToken=<PAT_WITH_READ_PACKAGES_SCOPE>

# 2. Scaffold
pnpm dlx @raynd/artx-create            # Interactive
pnpm dlx @raynd/artx-create my-project --template default --prefix ds  # Non-interactive

# 3. Build
cd my-project && pnpm install && pnpm build
```

### Creating a Release

```sh
# Bump versions in packages/artx-cli/package.json AND packages/artx-create/package.json
git add -A
git commit -m "chore: bump version to 0.1.9"
git tag v0.1.9
git push && git push --tags
# → release.yml builds binaries (5 platforms), publishes to GitHub Packages
```

---

## Code Conventions

### Rust
- Domain code: no I/O, no serde
- Adapters implement port traits
- `anyhow` for CLI errors, `thiserror` for domain errors
- 4-space indentation

### TypeScript/Astro
- Strict mode, ES modules
- 2-space indentation

### Commits
- Conventional commits enforced by commitlint
- Types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`

---

## CI/CD

### `ci.yml` — On push/PR to main
1. `cargo test --all` (Rust)
2. Build `artx-create` (TypeScript)
3. `biome check .` (all files)

### `release.yml` — On tag `v*`
1. Build binaries: darwin-x64, darwin-arm64, linux-x64, linux-arm64, windows-x64
2. Create GitHub Release with binaries attached
3. Publish `@raynd/artx-cli` + `@raynd/artx-create` to GitHub Packages

---

## Pitfalls

1. **postinstall 404**: npm postinstall downloads pre-built binaries. In monorepo dev, it skips (detects `pnpm-workspace.yaml`). For users, binaries must exist on GitHub releases.
2. **pnpm build approval**: Run `pnpm approve-builds` if prompted about ignored scripts.
3. **Rust indent**: `.editorconfig` sets 4 spaces for `*.rs`.
4. **TTY required for artx-create**: Non-interactive terminals fail. Use `--template` flag in CI.
5. **GitHub Packages auth**: Even reading requires a PAT with `read:packages` scope.
6. **Version bumping**: Bump BOTH `packages/artx-cli/package.json` and `packages/artx-create/package.json`.
7. **DTCG file extensions**: Use `.tokens.json` or `.tokens.yaml` per spec recommendation.

---

## Repositories

- **Main:** `git@github.com:raynd/artx.git`
- **Playground:** `git@github.com:raynd/artx-playground.git` (tests package consumption end-to-end)

# Prompt Context — Artx

> **Purpose:** Quick reference for diving into the project.
> **Status:** v0.6.15 — full install pipeline working ✅
> **Current version:** v0.6.15
> **Last updated:** 2026-06-24

## Project Overview

**Artx** is a Design System CLI for generating design tokens. It parses DTCG-compliant JSON token files and renders them to CSS, SCSS, JavaScript, and other formats.

- **Workspace:** 11 Rust crates + TypeScript packages (artx-create, artx-website)
- **Language:** Rust (CLI), TypeScript (tooling)
- **License:** MIT
- **Registry:** GitHub Packages (private, `@raynd` scope)

## Architecture (v0.6.0)

```
Crates:
├── artx-core          (domain handlers, token models, ports)
├── artx-parser        (DTCG JSON parsing)
├── artx-generate      (token value computation)
├── artx-render-{css,scss,js,json}  (output formatters)
├── artx-domain-{typography,colors,spacing}  (domain-specific handlers)
└── artx-cli           (CLI entry point, build commands)

TypeScript:
├── artx-create        (scaffolding tool)
└── artx-website       (documentation)
```

**Pipeline:** Parse → Resolve → Process (handlers) → Validate → Render

## Release & Publishing

| Component | Published to | Trigger |
|-----------|-------------|---------|
| `@raynd/artx-cli` | GitHub Packages | `v*` tag push |
| `@raynd/artx-create` | GitHub Packages | `v*` tag push |
| Binaries (Linux x64/arm64, macOS arm64, Windows x64) | GitHub Releases | `v*` tag push |

**Single workflow:** `.github/workflows/release.yml` handles builds, release, and npm publish.

**Key design decisions (v0.6.6+):**
- `bin/artx.js` is a JS wrapper that spawns `bin/artx-bin` (downloaded by postinstall)
- Postinstall uses GitHub API to download binary (private repo compatible)
- Token discovery: npm_config env → process.cwd() walk → __dirname walk → ~/.npmrc
- Scaffold copies parent `.npmrc` (with auth) into generated projects
- Generated projects include `pnpm-workspace.yaml` with `allowBuilds: {"@raynd/artx-cli": true}`
- CLI version in templates is injected dynamically from package.json

## Quick Start (End Users)

```sh
# Requires .npmrc with GitHub Packages auth:
# @raynd:registry=https://npm.pkg.github.com
# //npm.pkg.github.com/:_authToken=<PAT>

pnpm dlx @raynd/artx-create    # Scaffold new project
cd <project-name>
pnpm install                    # Installs CLI + downloads binary
pnpm build                      # Generates design tokens
```

## Quick Start (Development)

```sh
node: >=24.0.0
pnpm: >=10.29.0

pnpm install          # Install deps
pnpm test:cli         # Run all tests (82 passing)
pnpm lint             # Biome check (102 files)
cargo build --release # Build CLI binary
```

## Key Implementation Details

**Domain Handlers** (`artx-domain-*`):
- Each domain (Typography, Colors, Spacing) has its own crate
- Implement `DomainHandler` trait: `process()` and `validate()`
- Handler registry in `artx-core/src/domain/registry.rs`

**Serialization** (v0.6.0):
- All token types implement `Serialize/Deserialize`
- Direct DTCG serialization via `serde_json`

**Install Pipeline** (v0.6.15):
- `artx-create` scaffold: copies `.npmrc` from cwd, generates `pnpm-workspace.yaml`
- `artx-cli` postinstall: finds token, fetches release via GitHub API, downloads asset
- Binary stored as `bin/artx-bin`, invoked via `bin/artx.js` wrapper

## Important Files

- `package.json` — version, pnpm engines, scripts
- `.github/workflows/release.yml` — Single release workflow (build + publish)
- `packages/artx-cli/bin/artx.js` — JS wrapper for binary
- `packages/artx-cli/scripts/postinstall.js` — Binary download with GitHub API auth
- `packages/artx-create/src/scaffold.ts` — Project scaffolding (copies .npmrc, creates workspace yaml)
- `packages/artx-create/src/templates.ts` — Inline + file-based templates
- `templates/default/package.json.hbs` — Uses `{{cliVersion}}` placeholder
- `artx-core/src/domain/handler.rs` — DomainHandler trait

## Common Commands

```sh
cargo test --all              # Full test suite
cargo clippy --all            # Linting
cargo build --release -p artx-cli  # Build CLI only
pnpm lint                     # Biome check
pnpm format                   # Format with Biome
```

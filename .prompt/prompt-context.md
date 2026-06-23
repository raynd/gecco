# Prompt Context — Artx

> **Purpose:** Quick reference for diving into the project.
> **Status:** v0.6.13 — install pipeline working ✅
> **Current version:** v0.6.13
> **Last updated:** 2026-06-23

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
- Postinstall authenticates to GitHub using token from `.npmrc`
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

**Install Pipeline** (v0.6.13):
- `artx-create` scaffold: copies `.npmrc` from cwd, generates `pnpm-workspace.yaml`
- `artx-cli` postinstall: finds token in `.npmrc`, downloads platform binary with auth
- Binary stored as `bin/artx-bin`, invoked via `bin/artx.js` wrapper

## Important Files

- `package.json` — version, pnpm engines, scripts
- `.github/workflows/release.yml` — Single release workflow (build + publish)
- `packages/artx-cli/bin/artx.js` — JS wrapper for binary
- `packages/artx-cli/scripts/postinstall.js` — Binary download with auth
- `packages/artx-create/src/scaffold.ts` — Project scaffolding (copies .npmrc, creates workspace yaml)
- `packages/artx-create/src/templates.ts` — Inline + file-based templates
- `templates/default/package.json.hbs` — Uses `{{cliVersion}}` placeholder
- `artx-core/src/domain/handler.rs` — DomainHandler trait

## Known Issue: Binary Download 404 (to fix next session)

**Symptom:** `pnpm build` → "❌ artx binary not found" after install.  
**Root cause:** Postinstall gets HTTP 404 downloading from GitHub Releases.  
The `findGithubToken()` in `scripts/postinstall.js` searches `.npmrc` files by walking up from `__dirname` (deep inside `node_modules/.pnpm/@raynd+artx-cli@.../scripts/`), but never reaches the project root `.npmrc` where the token lives.

**Reproduction:**
```sh
cd /tmp && mkdir test && cd test
echo '@raynd:registry=https://npm.pkg.github.com' > .npmrc
echo '//npm.pkg.github.com/:_authToken=<PAT>' >> .npmrc
pnpm dlx @raynd/artx-create@0.6.13
cd my-design-system-test && pnpm install && pnpm build  # fails
node node_modules/@raynd/artx-cli/scripts/postinstall.js  # shows 404
```

**Fix needed in `packages/artx-cli/scripts/postinstall.js`:**
1. The token search walks up from `__dirname` (scripts/) but pnpm's virtual store path (`node_modules/.pnpm/...`) is 8+ levels deep — the 10-iteration limit doesn't reach project root
2. Better approach: also search from `process.cwd()` (the project root where `.npmrc` lives)
3. Or read `process.env.npm_config_//npm.pkg.github.com/:_authToken` which pnpm injects during install

**Quick test after fix:**
```sh
cd artx-playground/my-design-system-test
node node_modules/@raynd/artx-cli/scripts/postinstall.js
# Should print "✓ Installed artx to ..."
```

```sh
cargo test --all              # Full test suite
cargo clippy --all            # Linting
cargo build --release -p artx-cli  # Build CLI only
pnpm lint                     # Biome check
pnpm format                   # Format with Biome
```

# Prompt Context — Artx

> **Purpose:** Quick reference for diving into the project.
> **Status:** v0.6.2+ production ready - all lint errors fixed ✅
> **Current version:** v0.6.2+
> **Last updated:** 2026-06-23

## Project Overview

**Artx** is a Design System CLI for generating design tokens. It parses DTCG-compliant JSON token files and renders them to CSS, SCSS, JavaScript, and other formats.

- **Workspace:** 11 Rust crates + TypeScript packages (artx-create, artx-website)
- **Language:** Rust (CLI), TypeScript (tooling)
- **License:** MIT
- **Latest release:** v0.6.2 (June 2026)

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

## Versions & Releases

| Version | Status | Key Features |
|---------|--------|--------------|
| v0.4.1 | Previous | Legacy generic domain pipeline |
| v0.5.0 | ✅ Released | Domain-specific handler architecture |
| v0.6.0 | ✅ Released | Handler pipeline refactoring, direct serialization |
| v0.6.1 | ✅ Released | CI fixes (pnpm version) |
| v0.6.2 | ✅ Released | Lint stabilization fixes |
| v0.6.2+ | Current | All lint errors fixed, hex colors lowercase |

All releases tagged and pushed. Zero breaking changes.

## Current Status (2026-06-23)

✅ **Production Ready**
- Tests: 82 passing
- Clippy: 0 warnings
- Lint: 101 files, 0 errors
- Known Issues: None

## Quick Start

```sh
node: >=24.0.0
pnpm: >=10.29.0

pnpm install          # Install deps (respects engines field)
pnpm test:cli         # Run all tests (should be 82 passing)
pnpm lint             # Biome check (includes CSS files)
cargo build --release # Build CLI binary
```

## Key Implementation Details

**Domain Handlers** (`artx-domain-*`):
- Each domain (Typography, Colors, Spacing) has its own crate
- Implement `DomainHandler` trait: `process()` and `validate()`
- Handler registry in `artx-core/src/domain/registry.rs`
- Output: `ProcessedTokens` (serde_json::Value for flexibility)

**Serialization** (v0.6.0):
- All token types implement `Serialize/Deserialize`
- Direct DTCG serialization via `serde_json`
- No intermediate format needed
- All outputs (CSS, JSON, YAML) maintain 100% parity

**Testing:**
- 82 tests total (74 core + 8 golden master regression tests)
- Output parity verified across formats
- All Clippy warnings resolved
- All lint errors resolved (lowercase hex colors in renderers)

## Recent Fixes (2026-06-23)

**Commit `a1238ca`: Lint errors and dead code cleanup**
- ✅ CSS/JS renderers now output lowercase hex (#abc123 not #ABC123)
- ✅ Removed trailing newlines from generated files
- ✅ Cleaned up dead_code markers (documented test-only functions)
- ✅ Removed unused `OutputFormat::all_names()` method
- ✅ All 101 files pass biome lint

**Remaining #[allow(dead_code)] markers (4 legitimate):**
- `config.rs`: `schema` field (serde deserialization only)
- Domain handlers: test-only helper functions (documented)

## Important Files

- `Cargo.toml` (root) — workspace definition
- `package.json` — version, pnpm engines, scripts
- `packages/artx-cli/Cargo.toml` — CLI dependencies
- `artx-core/src/domain/handler.rs` — DomainHandler trait
- `artx-core/src/domain/registry.rs` — Handler registry
- `.github/workflows/ci.yml` — Pipeline config (pnpm v10, Node 24)
- `.github/workflows/release.yml` — Release automation (fixed in latest)

## Future Work

**Next domains:** Add Shadows, Borders, Effects using handler template  
**Handler template:** `artx-core/src/domain/handler_template.rs`  
**Breaking changes:** None planned before v1.0

## Common Commands

```sh
cargo test --all              # Full test suite
cargo clippy --all            # Linting
cargo build --release -p artx-cli  # Build CLI only
pnpm format                   # Format code with Biome
./target/release/artx --help  # CLI help
```

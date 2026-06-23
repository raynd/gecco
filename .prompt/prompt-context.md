# Prompt Context — Artx (Minimal)

> **Purpose:** Minimal handoff context for future work.
> **Status:** DTCG refactor complete; v0.4.1 released with all updates complete.
> **Last updated:** 2026-06-23
> **Current version:** v0.4.1 ✅

## Current baseline

1. Workspace uses 8 Rust crates (`artx-core`, `artx-parser`, `artx-generate`, 4 renderers, `artx-cli`).
2. Build pipeline is parser/resolver-based (`source.type: file`, JSON/YAML input).
3. Legacy `artx-source-yaml` path is removed.
4. Latest known test baseline: `cargo test --all` green (29 tests + 1 ignored).

## Latest Changes (v0.4.1)

- ✅ Installation workflow: auto-copy `.npmrc`, improved error messages
- ✅ Binary publishing: GitHub Actions automated builds (release-binaries.yml)
- ✅ Docs: Installation guides updated for v0.4.1
- ✅ Website: Foundation pages complete (Typography, Colors, Spacing documented)
- ✅ All 3 domains implemented: Typography (primary), Colors (basic), Spacing (basic)
- ✅ Tested and verified working

## Current Domains

| Domain | Status | Notes |
|--------|--------|-------|
| Typography | ✅ Production-ready | Modular scales, responsive sizing, all features |
| Colors | ✅ Working | Basic color token support |
| Spacing | ✅ Working | Basic spacing scale support |

## Quick commands

```sh
pnpm install
pnpm test:cli
pnpm lint
pnpm cli --help
```

## Pending items

- Verify GitHub Actions workflow published binaries to v0.4.1 release

## Notes

- Use DTCG 2025.10 as canonical format direction.
- `$extensions` is valid for Artx-specific metadata.
- If resuming docs work, first re-check for residual legacy snippets in website Astro pages and docs internal references.

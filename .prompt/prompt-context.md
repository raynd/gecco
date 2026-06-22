# Prompt Context — Artx (Minimal)

> **Purpose:** Minimal handoff context for future work.
> **Status:** DTCG-first refactor completed; docs migration mostly complete.
> **Last updated:** 2026-06-22

## Current baseline

1. Workspace uses 8 Rust crates (`artx-core`, `artx-parser`, `artx-generate`, 4 renderers, `artx-cli`).
2. Build pipeline is parser/resolver-based (`source.type: file`, JSON/YAML input).
3. Legacy `artx-source-yaml` path is removed.
4. Latest known test baseline: `cargo test --all` green (29 tests + 1 ignored).

## What remains relevant

- **Schemas/templates track** is documented in:
  - [`schemas-templates-analysis.md`](./schemas-templates-analysis.md)

## Quick commands

```sh
pnpm install
pnpm test:cli
pnpm lint
pnpm cli --help
```

## Notes

- Use DTCG 2025.10 as canonical format direction.
- `$extensions` is valid for Artx-specific metadata.
- If resuming docs work, first re-check for residual legacy snippets in website Astro pages and docs internal references.

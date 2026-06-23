# Prompt Context — Artx (Minimal)

> **Purpose:** Minimal handoff context for future work.
> **Status:** v0.4.1 released and stable. v0.5.0 (domain-specific architecture) ready for implementation.
> **Last updated:** 2026-06-23
> **Current version:** v0.4.1 ✅ | **Next:** v0.5.0 (roadmap ready)

## Current Baseline (v0.4.1)

1. Workspace uses 8 Rust crates (`artx-core`, `artx-parser`, `artx-generate`, 4 renderers, `artx-cli`).
2. Build pipeline: parser/resolver-based (`source.type: file`, JSON/YAML input).
3. Legacy `artx-source-yaml` path removed.
4. Test baseline: `cargo test --all` green (29 tests + 1 ignored).
5. 3 domains working: Typography (full), Colors (basic), Spacing (basic).

## v0.4.1 Completed

- ✅ Installation: auto-copy `.npmrc`, improved error messages, binary builds
- ✅ Docs: Installation, CLI, foundation pages (Typography, Colors, Spacing)
- ✅ Website: Foundation pages complete
- ✅ All tested and verified working

## v0.5.0 Roadmap (Ready for Implementation)

**Goal:** Refactor from generic → domain-specific handlers to support future growth.

**Current blocker:** `to_legacy_batch()` bridge loses domain info; blocks Shadows, Borders, Theming.

**Solution:** Create domain-specific crates with handler trait.

### Estimated Effort
- **Sequential:** 5-6 days
- **Parallel (Phases 2-4 simultaneous):** 3-4 days

### Implementation Phases
1. **Phase 1 (3-4h):** Handler trait & infrastructure
2. **Phase 2 (5-6h):** Typography domain handler
3. **Phase 3 (4-5h):** Colors domain handler
4. **Phase 4 (2-3h):** Spacing domain handler
5. **Phase 5 (3-4h):** Integration, cleanup, docs

### Result
- 3 new crates: `artx-domain-{typography,colors,spacing}`
- Zero breaking changes to CLI
- Foundation for Shadows, Borders, Effects, etc.
- Full backward compatibility via feature gates

**See:** `.prompt/domain-architecture-roadmap.md` for detailed implementation plan

## Quick commands

```sh
pnpm install
pnpm test:cli
pnpm lint
pnpm cli --help
```

## Architecture Resources

For v0.5.0 planning/implementation:
- **Architecture analysis:** `.prompt/architecture-refactor-plan.md`
- **Implementation roadmap:** `.prompt/domain-architecture-roadmap.md`

## Pending items

- Verify GitHub Actions workflow published binaries to v0.4.1 release
- Implement v0.5.0 roadmap (ready for another model)

## Notes

- Use DTCG 2025.10 as canonical format direction.
- `$extensions` is valid for Artx-specific metadata.
- If resuming docs work, first re-check for residual legacy snippets in website Astro pages and docs internal references.

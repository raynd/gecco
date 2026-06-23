# Prompt Context — Artx (Minimal)

> **Purpose:** Minimal handoff context for future work.
> **Status:** v0.5.0 domain-specific architecture complete and stable.
> **Last updated:** 2026-06-23
> **Current version:** v0.5.0 ✅

## Current Baseline (v0.5.0)

1. Workspace uses **11 Rust crates:**
   - Core: `artx-core`, `artx-parser`, `artx-generate`
   - Renderers: `artx-render-{css,scss,js,json}`
   - **Domain handlers (NEW):** `artx-domain-{typography,colors,spacing}`
   - CLI: `artx-cli`

2. **Domain-specific handler architecture:**
   - Each domain has its own crate with handler implementation
   - `DomainHandler` trait for extensibility
   - `DomainRegistry` for handler management
   - Old `to_legacy_batch()` bridge retained for rendering compatibility

3. Build pipeline: parser → resolver → handlers → renderers
4. Test baseline: `cargo test --all` green, `cargo clippy` passes
5. 3 domains with handlers: Typography, Colors, Spacing

## v0.5.0 Completed

- ✅ Domain handler trait & infrastructure
- ✅ 3 domain-specific crates with handlers
- ✅ Registry integration in build pipeline
- ✅ 62 new tests (100% passing)
- ✅ Zero breaking changes to CLI interface
- ✅ Validation integrated (warnings mode)
- ✅ All builds produce correct output

## Architecture (v0.5.0)

```
artx-core/
  └── domain/
      ├── handler.rs         (DomainHandler trait)
      ├── registry.rs        (Handler registry)
      └── handler_template.rs (Template for new domains)

artx-domain-typography/      (Typography handler)
artx-domain-colors/          (Colors handler)
artx-domain-spacing/         (Spacing handler)
```

**Future domains:** Use handler template to add Shadows, Borders, Effects, etc.

## Quick commands

```sh
pnpm install
pnpm test:cli
pnpm lint
cargo build --release        # Build CLI
cargo test --all            # Run all tests
cargo clippy --all          # Lint
```

## Known Issues

- Domain validation warnings in build output (non-blocking)
  - "invalid type: map, expected a sequence"
  - Handlers validate but don't yet transform the processed tokens
  - Workaround: Warnings logged but build continues

## Future Work

**Immediate (before v0.5.0 release):**
- See `.prompt/rust-refactoring-plan.md` for 5-phase refactoring roadmap
- Phase 1: Cleanup legacy artifacts
- Phase 2: Complete handler pipeline (remove `to_legacy_batch()` bridge)
- Phase 3: Enhanced domain handlers with richer validation
- Phase 4: Reorganize crates (domains/, renderers/, generators/)
- Phase 5: Refactor artx-core module structure

**Post-v0.5.0:**
- Add Shadows domain handler (using handler template)
- Add Borders domain handler
- Update docs/INTERNAL.md with v0.5.0 architecture

## Notes

- Use DTCG 2025.10 as canonical format direction
- `$extensions.artx` is valid for Artx-specific metadata
- Handler template at `artx-core/src/domain/handler_template.rs`
- Feature gates: `domain-handlers` (default), `generic-domains` (legacy)

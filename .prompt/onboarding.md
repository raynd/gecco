# AI Onboarding (Fast Jump-In)

Read in this order:
1. `.prompt/context.md` — current state snapshot (Phases 0–7 complete, Phase 8 starting)
2. `.prompt/knowledge/README.md` — architecture doc index + ownership rules
3. `.prompt/knowledge/architecture/04-crate-map.md` — current hexagonal workspace structure
4. `.prompt/knowledge/plans/roadmap.md` — Phase 8 timeline + priorities
5. `.prompt/knowledge/plans/implementation-tracker.md` — detailed task breakdown

## Current baseline (as of 2026-08-11)

- Core product: `packages/artx-cli` (Rust, strict hexagonal architecture)
- **Domains:** `artx-domain-tokens`, `artx-domain-components` (pure, zero-dependency)
- **Ports:** `artx-port-inbound`, `artx-port-outbound` (trait contracts)
- **Adapters:** 14 crates (5 inbound, 9 outbound)
- **Output formats:** CSS, SCSS, JavaScript, JSON, Manifest, Storybook (+ component renderers)
- **Tests:** ✅ All passing (workspace-level: 77 domain-tokens, 14 manifest, 3 storybook)
- **Docs:** ✅ All consistent (24+ pages migrated to current crate naming)

## Current short-term focus (Phase 8)

Figma → DTCG integration:
- Figma API client + authentication
- Variable type mapping (Figma → DTCG)
- DTCG token generation from Figma collections
- CLI entry point: `artx fetch --source figma`

## Skills

- `ui-components` skill available for UI/design-system/component architecture work
- Use Zed-configured skills when available; treat them as active context
- Don't add repository-local `skills.md`; skills are managed externally

## Guardrails

- **Hexagonal architecture is law** — Cargo.toml dependency order enforces it; no shortcuts
- **Domains have zero dependencies** — all I/O goes through adapters
- **Ports are contracts only** — no implementations in port crates
- **CLI is the only composition root** — all DI via Container in `artx-cli/src/lib.rs`
- Don't describe storybook/manifest as future work (both are current state)
- Keep `.prompt/context.md` + `.prompt/knowledge/` in sync with code changes

## Phase 8 entry points (Figma integration)

- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/lib.rs` — **start here**
- Reference: `packages/artx-cli/crates/adapters/inbound/tokens-file/src/lib.rs` (JSON parser pattern)

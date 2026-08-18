# AI Onboarding (Fast Jump-In)

Read in this order:
1. `.prompt/context.md` — current state snapshot (Phases 0–8 complete, Phase 9 planning)
2. `.prompt/knowledge/README.md` — architecture doc index + ownership rules
3. `.prompt/knowledge/architecture/04-crate-map.md` — current hexagonal workspace structure
4. `.prompt/knowledge/plans/implementation-tracker.md` — detailed task breakdown
5. `.prompt/knowledge/plans/phase-9-figma-foundation.md` — Phase 9 design system fetching plan

## Current baseline (as of 2026-08-18)

- Core product: `packages/artx-cli` (Rust, strict hexagonal architecture)
- **Domains:** `artx-domain-tokens`, `artx-domain-components` (pure, zero-dependency)
- **Ports:** `artx-port-inbound`, `artx-port-outbound` (trait contracts)
- **Adapters:** 14 crates (5 inbound, 9 outbound)
- **Output formats:** CSS, SCSS, JavaScript, JSON, Manifest, Storybook (+ component renderers)
- **Tests:** ✅ All passing (workspace-level: 77 domain-tokens, 14 manifest, 3 storybook, 31 figma)
- **Docs:** ✅ All consistent (45+ pages, Figma adapter docs included)
- **Phase 8:** ✅ Figma integration complete (single-domain colors/typography/spacing support)

## Current short-term focus (Phase 9)

Multi-domain Figma design system fetching:
- Agnostic collection discovery (config-driven, not hard-coded)
- Responsive value extraction (typography/spacing keyed by breakpoint)
- Breakpoint collection support
- Multi-domain foundation in single Figma source
- Backward-compatible with Phase 1–6 config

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

## Phase 9 entry points (Multi-Domain Figma Foundation)

- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/transform.rs` — extend type mappings, add discovery
- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/config.rs` — extend Figma source schema
- `packages/artx-cli/src/domain/config.rs` — ensure schema propagation
- Reference: `.prompt/knowledge/plans/phase-9-figma-foundation.md` (full plan)

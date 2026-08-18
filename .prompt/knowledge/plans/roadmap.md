# Roadmap

## ✅ Complete (Phases 0–8)

- **Hexagonal restructure (Phases 0–5, 2026-06-30).** ✅ Done
  - Full ports-and-adapters layout (`artx-<layer>-<role>-<subject>` naming)
  - Domains: `artx-domain-tokens`, `artx-domain-components`
  - Ports: `artx-port-inbound`, `artx-port-outbound`
  - Adapters: 14 inbound/outbound crates
  - Byte-stable output (parity-guarded)

- **Component domain (Phase 6, 2026-07-31).** ✅ Done
  - `artx-domain-components` AST implementation
  - JSON inbound adapter (`artx-adapter-components-json`)
  - React TSX renderer (`artx-adapter-render-react`)
  - Handlebars renderer (`artx-adapter-render-hbs`)
  - CLI command: `artx component`

- **Verification + docs (Phase 7, 2026-08-11).** ✅ Done
  - All workspace tests passing (77 domain-tokens, 14 manifest, 3 storybook)
  - Docs IA migration (45+ pages updated to current crate naming)
  - `.prompt/context.md` refactored to hexagonal structure
  - Implementation tracker updated with completion status

- **Figma → DTCG integration (Phase 8, 2026-08-18).** ✅ Done
  - `artx-adapter-tokens-figma` API client with auth + retry/backoff
  - Figma variable types → DTCG type mapping (scope-driven)
  - Token transformation + alias resolution + inlining
  - DTCG output generation with multi-mode support
  - CLI: per-domain `source.type: figma` configuration
  - 31 unit tests + integration tests + parity validation
  - Production-ready adapter docs + example project

- **Website cleanup (2026-08-18).** ✅ Done
  - Deleted redundant `packages/artx-website` (legacy Markdoc site)
  - `/docs` (Astro 6.4.5 + Starlight) is now single source of truth
  - Prompt files consolidated, reduced from ~750 to ~290 LOC

## 🔄 Next (Short-term: Phase 9)

- **Multi-domain Figma foundation fetching (Phase 9, Starting 2026-08-18)**
  - Agnostic collection discovery (config-driven, not hard-coded)
  - Responsive value extraction (typography/spacing keyed by breakpoint)
  - Breakpoint collection support
  - Multi-domain Figma source (colors, typography, spacing, breakpoints in one file)
  - Extended config schema: `collection`, `types`, `breakpoints_from`, `responsive_mode`
  - New parity example: `examples/storybook-figma-foundation/`
  - Docs extension: responsive model explanation + troubleshooting
  - Comprehensive fixture-based tests (45+ test suite)
  - **Estimated timeline**: 5–8 days (6 phases)

- Typography ergonomics refinements
  - Validate scale names at generation time
  - Enforce minimum 8-step harmonized scales
  - Dynamic Storybook scale metadata rendering

- Shared bare overlay primitive architecture
  - dialog bar, modal, cookie disclaimer, confirm dialog
  - Storybook coverage + composition examples

## Later (Long-term, Intentionally Sparse)

- Additional framework code targets (Web Components, Vue, Svelte) as `artx-adapter-render-*`
- Publish/report outbound ports (`TokenPublish`, `TokenReport`)
- Figma Styles API integration (separate from Variables API)
- Harness platform end goal (design-system-in-a-box) — only as validated goals land
- Component generation for additional frameworks/platforms


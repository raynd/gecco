# Roadmap

## ✅ Now (Complete: Phases 0–7)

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
  - Docs IA migration (24+ pages updated to current crate naming)
  - `.prompt/context.md` refactored to hexagonal structure
  - Implementation tracker updated with completion status

## 🔄 Next (Short-term: Phase 8)

- **Figma → DTCG integration (Phase 8, Starting 2026-08-11)**
  - Scaffold: `artx-adapter-tokens-figma` API client
  - Figma variable types → DTCG type mapping
  - Token transformation + alias resolution
  - DTCG output generation (`.tokens.json`)
  - CLI: `artx fetch --source figma`
  - Tests + documentation

- Typography ergonomics refinements (already partially done)
  - Validate scale names at generation time
  - Enforce minimum 8-step harmonized scales
  - Dynamic Storybook scale metadata rendering

- Shared bare overlay primitive architecture
  - dialog bar, modal, cookie disclaimer, confirm dialog
  - Storybook coverage + composition examples

## Later (Long-term, Intentionally Sparse)

- Additional framework code targets (Web Components, Vue, Svelte) as `artx-adapter-render-*`
- Publish/report outbound ports (`TokenPublish`, `TokenReport`)
- Harness platform end goal (design-system-in-a-box) — only as validated goals land
- Component generation for additional frameworks/platforms

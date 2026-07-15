# Artx Initiative

## Epics
- Artx CLI (token engine)
- Artx Component Codegen (component engine)

### Artx CLI — Vision Notes
Artx CLI is the **core product engine**: a Rust-first, hexagonal pipeline that
turns design inputs into stable, production-ready artifacts. It is standards-based
(DTCG) and framework-agnostic.

It covers:
- **Input adapters**: DTCG token files (JSON/YAML), the DTCG 2025.10 resolver
  (file/mode responsive), generator presets (modular typography), and future
  external sources (e.g. Figma/API connectors).
- **Core domain pipeline**: parse → normalize → resolve → validate → render, with
  source-agnostic processing after domain construction.
- **Output adapters**: CSS, SCSS, JS, JSON, Manifest, and Storybook generation.
- **Contract-first delivery**: manifest JSON as the stable downstream contract.
- **Developer workflow**: simple CLI commands for local dev and CI.
- **Extensibility model**: adapter-based architecture so new input/output formats
  are added without changing core business logic.

### Artx Component Codegen — Vision Notes
A second domain that translates **UI component specifications** into working code
for multiple frameworks, reusing the same hexagonal engine and the resolved tokens
from the token domain.

It covers:
- **Component domain** (`artx-domain-components`): a pure AST for components —
  props, states, slots, variants, and token bindings.
- **Inbound**: component spec JSON (and future spec sources) via
  `ComponentSpecSource`.
- **Outbound code adapters**: React/TSX and Handlebars + Zag.js (headless
  interaction) generators, extensible to further frameworks via `ComponentRenderer`.
- **Token integration**: components reference resolved tokens through ports, never
  a direct cross-domain dependency.

## Architecture posture
Two **pure, independent domains** behind **direction-split ports**, with all I/O in
adapters and the CLI as the composition root. Dependency rules are
compiler-enforced (see `architecture/02-hexagonal-principles.md`). In SDLC terms,
Artx owns the full lifecycle from source ingestion to consumable build outputs and
generated component code across product teams and ecosystems.

Architecture reference map:
- `.prompt/knowledge/README.md`
- `.prompt/knowledge/architecture/README.md`

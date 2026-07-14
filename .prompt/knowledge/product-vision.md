# Artx Inititative

## Epics
- Artx cli

### Artx CLI — Vision Notes
Artx CLI is the **core product engine** of the initiative: a Rust-first, hexagonal
token pipeline that turns design inputs into stable, production-ready artifacts.

It covers:
- **Input adapters**: DTCG token files, generator presets (e.g. modular typography),
  and future external sources (e.g. Figma/API connectors).
- **Core domain pipeline**: parse → normalize → resolve → validate → render, with
  source-agnostic processing after token registry creation.
- **Output adapters**: CSS, SCSS, JS, JSON, Manifest, and Storybook story generation.
- **Contract-first delivery**: manifest JSON as stable downstream contract for UI
  consumers, docs, and Storybook.
- **Developer workflow**: simple CLI commands (`init`, `build`, domain/format targets,
  dry-run mode) for local development and CI pipelines.
- **Extensibility model**: adapter-based architecture so new input/output formats can
  be added without changing core business logic.
- **Quality/SDLC surfaces**: tests per crate, deterministic output behavior, CI build
  validation, docs integration, and release packaging through npm + binary strategy.

In SDLC terms, Artx CLI is responsible for the full token lifecycle from source
ingestion to consumable build outputs across product teams and ecosystems.

Architecture reference map:
- `.prompt/knowledge/README.md`
- `.prompt/knowledge/architecture/README.md`

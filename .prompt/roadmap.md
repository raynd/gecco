# Roadmap — Artx

> **Current version:** 0.1.8
> **Last updated:** 2026-06-22
> **Spec reference:** [W3C DTCG 2025.10](https://www.designtokens.org/tr/2025.10/format/)

---

## ✅ Completed (v0.2.0) — DTCG-First Architecture Live

> **Date:** 2026-06-22  
> **Phases:** 1-11 complete (9 DTCG phases + 2 pipeline migration phases)

### Phases 1-9: DTCG Model & Separation of Concerns
- W3C DTCG 2025.10 canonical token model (13 types)
- Unified JSON/YAML parser with auto-detection
- Reference resolver with cycle detection
- Scale generator crate (separated from compiler)
- artx convert command (format conversion)
- artx generate command (token production)
- Full integration & verification

### Phases 10-11 + Steps 12-17: Pipeline Migration & Cleanup
- **Step 12:** Updated config.rs with GenerateConfig
- **Step 13:** Rewrote build.rs with new pipeline (parse → resolve → render)
- **Step 14:** Migrated all token files to DTCG format
- **Step 15:** Removed artx-source-yaml crate
- **Step 16:** Removed legacy code from artx-core (compute.rs, ports, etc.)
- **Step 17:** Final verification & cleanup
- **Phase 11 (bonus):** Automatically resolved by cleaning up all dead code

### Results
- 8 focused crates (artx-source-yaml removed)
- 29 passing tests (0 warnings)
- 87 files lint-clean
- Output byte-identical to baseline ✅
- **NEW:** Domain-agnostic compiler (add colors/spacing with zero code changes)

---

## 🚧 Next — Optional Enhancements

- Hexagonal architecture (Rust): domain, ports, adapters
- Typography domain: modular scales, responsive multipliers, mobile-first cascade
- Renderers: CSS (two-layer), SCSS, JS (ES modules), JSON — all generic `TokenBatch`
- Multi-domain config format (`artx.config.yaml`)
- CLI: `init`, `build`, `validate`, `clean`, `convert`, `generate`
- DTCG domain model (`dtcg.rs` — all spec types + composite types)
- `artx-parser` crate (JSON + YAML → `ResolvedTokenBatch`)
- Resolver module (alias resolution, cycle detection)
- `artx-generate` crate (scale math separated from compiler)
- `artx generate` command (produce tokens from scale presets)
- `artx convert` command (JSON↔YAML format conversion)
- Custom YAML token format (partially DTCG-aligned)
- JSON schemas for config validation
- Starter templates: `default` (5 tokens), `minimal` (2 tokens)
- Scaffolder (`@raynd/artx-create`): interactive + non-interactive
- 8 modular scale preset packages (`@artx/typography-scale-*`)
- Website: Astro, landing page, docs, dark/light mode, dogfooding
- Examples: `minimal` (vanilla HTML), `react` (React 18 + TS + Vite)
- CI/CD: GitHub Actions (test on push, build+publish on tag)
- Release workflow: 5 platform binaries + GitHub Packages
- Pre-commit: husky + lint-staged + commitlint
- Developer documentation: Starlight (33 pages)

---

## 🔮 Planned (Post-Migration)

| Feature | Priority | Notes |
|---------|----------|-------|
| Colors domain (`$type: color`) | High | Token files + config entry — no code changes |
| Spacing domain (`$type: dimension`) | High | Same |
| Resolver support (theming) | Medium | Light/dark mode via `.resolver.json` |
| Figma API source adapter | Medium | Fetch → DTCG model → compile |
| Watch mode (`artx build --watch`) | Medium | File watcher + rebuild |
| Component tokens (shadow, border) | Low | Composite types from spec |
| Deploy docs site | Low | GitHub Pages or Vercel |

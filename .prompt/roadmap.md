# Roadmap — Artx

> **Current version:** 0.2.0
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

1. Direct DTCG renderer support (remove `to_legacy_batch()` bridge)
2. Resolver theming profiles (`.resolver.json`)
3. Figma source adapter
4. Watch mode (`artx build --watch`)
5. Composite token expansion (shadow, border, typography ergonomics)

---

## 🔮 Planned (Post-Migration)

| Feature | Priority | Notes |
|---------|----------|-------|
| Colors domain (`$type: color`) | ✅ Done | Config + token files wired in website/examples/templates |
| Spacing domain (`$type: dimension`) | ✅ Done | Config + token files wired in website/examples/templates |
| Resolver support (theming) | Medium | Light/dark mode via `.resolver.json` |
| Figma API source adapter | Medium | Fetch → DTCG model → compile |
| Watch mode (`artx build --watch`) | Medium | File watcher + rebuild |
| Component tokens (shadow, border) | Low | Composite types from spec |
| Deploy docs site | Low | GitHub Pages or Vercel |

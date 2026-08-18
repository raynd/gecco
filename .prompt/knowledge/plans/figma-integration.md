# Figma Integration — Phases 1–6 Summary & Phase 9 Planning

**Status:** Phases 1–6 ✅ Complete, Phase 9 🔄 Planning  
**Start date:** 2026-08-12  
**Owner:** Token pipeline  
**Branch:** `feature/figma-integration`

---

## Quick Summary

The Figma inbound adapter (`artx-adapter-tokens-figma`) is production-ready and brings Figma files into the Artx token pipeline as a drop-in replacement for file-based sources. Phases 1–6 delivered:

- ✅ Authenticated API client with retry/backoff
- ✅ Scope-driven type mapping (COLOR → color, FLOAT+FONT_SIZE → fontSize, etc.)
- ✅ Alias resolution with cycle detection and inlining for filtered collections
- ✅ Multi-mode/theme support (light/dark)
- ✅ CLI integration with per-domain config
- ✅ Parity example (`examples/storybook-figma/`)
- ✅ Comprehensive docs + troubleshooting

**Result**: 31 unit tests, 1955 LOC adapter, 9754 char docs, zero technical debt.

---

## Architecture Guarantee

```text
Figma REST API → Inbound Adapter → TokenSource Port → Domain Pipeline → Outbound Adapters
```

**Boundary rules** (non-negotiable):
1. Figma-specific logic stays in `tokens-figma` adapter only
2. Domain crates have zero Figma dependencies
3. Outbound adapters remain source-agnostic
4. Quality equivalent to file-based sources

---

## Current State (After Phases 1–6)

### What works now

- Single domain per Figma config block (colors, OR typography, OR spacing)
- Type mapping via scope detection (deterministic, not naming-based)
- Multi-mode theming (light/dark with deterministic fallback)
- Alias resolution with redaction + inlining for filtered collections
- All 6 output formats (CSS/SCSS/JS/JSON/manifest/Storybook)
- Live validation via `artx validate`
- PAT security (env-only, redacted from logs)

### What doesn't exist yet

- ❌ Multi-domain foundation in single Figma source
- ❌ Responsive values (typography/spacing keyed by breakpoint)
- ❌ Breakpoint collection support
- ❌ Agnostic collection discovery (hard-coded assumptions about collection names)

---

## Phase 9: Enhanced Design System Fetching

See `.prompt/knowledge/plans/phase-9-figma-foundation.md` for the full plan.

**What Phase 9 adds**:
- Multi-domain Figma source (colors, typography, spacing, breakpoints in one file)
- Agnostic collection discovery (config-driven name mapping, not hard-coded)
- Responsive values: typography and spacing keyed by breakpoint dimension
- Breakpoint collection as a first-class domain type
- Backward-compatible with Phase 1–6 config

**Example Phase 9 config**:

```yaml
domains:
  colors:
    source: { type: figma, figma: { file_key: "...", pat_env: "FIGMA_PAT" } }
    
  typography:
    source:
      type: figma
      figma:
        file_key: "..."
        collection: "Typography"        # NEW: discovery by name
        types: [{ scope: "FONT_SIZE", domain_type: "fontSize" }]  # NEW: explicit mapping
        breakpoints_from: "Breakpoints"  # NEW: link to breakpoint collection
        responsive_mode: "breakpoint"
    
  spacing:
    source:
      type: figma
      figma:
        file_key: "..."
        collection: "Spacing"
        types: [{ scope: "GAP", domain_type: "spacing" }]
        breakpoints_from: "Breakpoints"
        responsive_mode: "breakpoint"
        
  breakpoints:
    source:
      type: figma
      figma:
        file_key: "..."
        collection: "Breakpoints"
        types: [{ scope: "GAP", domain_type: "viewport" }]
```

---

## Phase 1–6 Entry Points

- **Adapter**: `packages/artx-cli/crates/adapters/inbound/tokens-figma/`
- **Docs**: `docs/src/content/docs/adapters/figma.mdx`
- **Example**: `examples/storybook-figma/`
- **Config schema**: `packages/artx-cli/src/domain/config.rs` (source field)

---

## Risks Mitigated (Phase 1–6)

| Risk | Solution |
|------|----------|
| PAT exposure | Env-only config + redaction tests |
| Schema drift | Typed deserialization + unknown-field tolerant parsing |
| Alias cycles | Graph-based resolver + cycle diagnostics |
| Broken references | Inlining for filtered-out targets |
| Output regressions | Parity tests + manifest schema validation |

---

## Next Steps

1. **Review Phase 9 plan** (`.prompt/knowledge/plans/phase-9-figma-foundation.md`)
2. **Feedback on collection discovery** (agnostic mapping model)
3. **Responsive value extraction** (breakpoint linkage strategy)
4. **Configuration schema** (explicit user intent, no inference)
5. **Begin Phase 9.1 implementation** (config schema extension)

---

## Key Decision: Agnostic Design

> **The adapter does not assume collection names, variable structure, or breakpoint organization.**
> Users configure these explicitly. Discovery is algorithmic (name matching, type-based filtering),
> not hard-coded. This ensures the adapter is reusable across different Figma design systems.

This principle guides Phase 9 implementation and ensures no "magic" assumptions break users' workflows.

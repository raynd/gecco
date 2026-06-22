# Architecture — Artx (Current State — v0.2.0)

> **Purpose:** Current hexagonal architecture reference after DTCG migration.
> **Status:** ✅ Production ready (legacy pipeline removed)
> **Last updated:** 2026-06-22

---

## Hexagonal Architecture

```text
Token Files (JSON/YAML)
        │
        ▼
   artx-parser
        │
        ▼
resolver::resolve_batch
        │
        ▼
 to_legacy_batch bridge
        │
        ▼
  Renderers (CSS/SCSS/JS/JSON)
```

Optional generation path:

```text
generate config → artx-generate → token file → parser
```

---

## Workspace Crates (8)

| Crate | Purpose |
|---|---|
| `artx-core` | DTCG domain model, resolver, naming, shared models, renderer port |
| `artx-parser` | JSON/YAML token parsing into `ResolvedTokenBatch` |
| `artx-generate` | Scale-based token generation |
| `artx-render-css` | CSS custom properties renderer |
| `artx-render-scss` | SCSS variables renderer |
| `artx-render-js` | JavaScript module renderer |
| `artx-render-json` | JSON renderer |
| `artx-cli` | CLI commands, config loading, orchestration |

> Removed: `artx-source-yaml`, legacy pipeline module, typography compute module.

---

## Core Flow by Command

| Command | Flow |
|---|---|
| `artx build` | config → (optional generate) → parse → resolve → bridge → render → write |
| `artx generate` | config/preset → generator → DTCG tokens (yaml/json) |
| `artx convert` | parse → resolve → serialize format |
| `artx validate` | parse + resolver validation checks |

---

## Config Model (Current)

- `source.type: file` is the active source path (auto-detects json/yaml by extension).
- `generate:` is optional per domain.
- Multi-domain configs are supported (`typography`, `colors`, `spacing`, etc.).

Example:

```yaml
domains:
  typography:
    source:
      type: file
      config: ./tokens/typography.tokens.yaml
    output:
      directory: ./build/typography
      filename: tokens
      formats: [css, scss, js, json]
  colors:
    source:
      type: file
      config: ./tokens/colors.yaml
    output:
      directory: ./build/colors
      filename: tokens
      formats: [css, json]
```

---

## Notes for Contributors

1. Keep domain logic in `artx-core` pure (no file/network I/O).
2. Add new token domains via config + token files first; avoid code changes unless necessary.
3. Renderers must remain generic over `TokenBatch`.
4. Prefer extending parser/resolver contracts over domain-specific branching.

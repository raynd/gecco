# 04 — Rust Crate Map

> **Status:** target architecture (hexagonal restructure in progress)
> **Naming grammar:** every crate is `artx-<layer>-<role>-<subject>`.
> Directories group by layer/direction; crate names are globally unique,
> publishable, and greppable (`rg "artx-adapter"` finds every adapter).

## Why this layout

Artx is evolving from a single-domain token engine into a two-domain platform:
it processes **DTCG tokens** *and* **UI component specifications**, emitting both
style artifacts and framework code. A strict ports-and-adapters layout keeps the
two domains pure and lets new sources/targets be added without touching domain
logic.

## Target workspace tree

```
crates/
├── cli/                     → artx-cli                      # composition root (bin, DI)
│
├── domain/
│   ├── tokens/              → artx-domain-tokens            # DTCG AST, resolution, math
│   └── components/          → artx-domain-components        # UI component AST (props/states/slots)
│
├── ports/
│   ├── inbound/             → artx-port-inbound             # source/reader traits
│   └── outbound/            → artx-port-outbound            # render + sink (+ publish/report) traits
│
└── adapters/
    ├── inbound/
    │   ├── tokens-file/     → artx-adapter-tokens-file       # YAML/JSON → tokens
    │   ├── tokens-preset/   → artx-adapter-tokens-preset     # scale/preset generation → tokens
    │   ├── tokens-figma/    → artx-adapter-tokens-figma      # (planned) Figma API → tokens
    │   └── components-json/ → artx-adapter-components-json    # spec JSON → components
    └── outbound/
        ├── render-css/      → artx-adapter-render-css
        ├── render-scss/     → artx-adapter-render-scss
        ├── render-js/       → artx-adapter-render-js
        ├── render-json/     → artx-adapter-render-json
        ├── render-manifest/ → artx-adapter-render-manifest
        ├── render-storybook/→ artx-adapter-render-storybook
        ├── render-react/    → artx-adapter-render-react      # (planned) component AST → TSX
        ├── render-hbs/      → artx-adapter-render-hbs         # (planned) Handlebars + Zag.js
        └── sink-fs/         → artx-adapter-sink-fs            # filesystem writer
```

## Naming convention (5 rules)

1. **`artx-` prefix on every crate** — publishable, collision-free, greppable.
2. **No redundant `_adapter` suffix** — the `adapters/inbound|outbound/` path
   already says it; crate names stay short.
3. **Role nouns, tech as trailing subject** — inbound role `tokens`/`components`
   + format; outbound role `render`/`sink` + target. No verb/noun mixing.
4. **Ports split by direction, not `source`/`sink`** — `sink` is only one
   outbound port (alongside `render`, `publish`, `report`); `outbound` is the
   accurate umbrella.
5. **Layer-first ordering** — crates sort by architectural layer in listings.

## File-move map (from current → target)

Current single `crates/core` splits into two domains + two port crates; parser
and generator become inbound adapters; renderers become outbound adapters.

| Current path | Target crate |
|---|---|
| `core/src/model/*` (token, registry, resolved, render, expression_*, value_expression) | `artx-domain-tokens` (`ast`, `resolve`, `expr` modules) |
| `core/src/domain/{resolver,overrides,naming,format,errors}.rs` | `artx-domain-tokens` |
| `core/src/domain/{handler,registry}.rs` + `domain/{typography,colors,spacing}/*` | `artx-domain-tokens` (domain handlers submodule) |
| *(new)* component AST, props/states/slots | `artx-domain-components` |
| `core/src/ports/source.rs` | `artx-port-inbound` (`TokenSource`, future `ComponentSpecSource`) |
| `core/src/ports/{renderer,sink,publish,report}.rs` | `artx-port-outbound` |
| `crates/parser/*` (json/yaml/resolver) | `artx-adapter-tokens-file` |
| `crates/generator/*` (scale, typography) | `artx-adapter-tokens-preset` |
| `crates/renderer/css` | `artx-adapter-render-css` |
| `crates/renderer/scss` | `artx-adapter-render-scss` |
| `crates/renderer/js` | `artx-adapter-render-js` |
| `crates/renderer/json` | `artx-adapter-render-json` |
| `crates/renderer/manifest` | `artx-adapter-render-manifest` |
| `crates/renderer/storybook` | `artx-adapter-render-storybook` |
| `crates/cli/*` | `artx-cli` (composition root — unchanged role) |

## Responsibility split

- **domain** crates define the **what** (pure types + computation, zero I/O).
- **ports** crates define the **contracts** (traits only, depend only on domains).
- **adapters** define the **how** (I/O, formats, frameworks; depend only on ports).
- **cli** is the **orchestrator** (depends on everything; wires adapters to ports).

See `02-hexagonal-principles.md` for the enforced dependency rules.

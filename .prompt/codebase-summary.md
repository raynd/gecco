# Codebase & Architecture Summary

## 01-system-overview.md

# 01 — System Overview

## What Artx is

Artx is a Rust-first, standards-based, framework-agnostic platform centered on a
CLI (`artx-cli`). It transforms design inputs into production outputs across two
domains:

1. **Design tokens** — ingest DTCG sources/presets, resolve + evaluate, and emit
   CSS, SCSS, JS, JSON, a versioned manifest, and Storybook stories.
2. **UI components** — (in progress) ingest component specifications and emit
   working framework code (React/TSX, Handlebars + Zag.js), driven by the same
   hexagonal engine.

## Core products in the repo

- `packages/artx-cli`: Rust token/component engine and CLI runtime
- `packages/artx-typography`: published modular-scale presets (DTCG + resolver sets)
- `packages/artx-create`: TypeScript scaffolder
- `docs/`: Astro/Starlight documentation app
- `examples/storybook`: consumer example using generated CSS + manifest data

## Primary lifecycle

1. Ingest sources (DTCG token files, presets, resolver sets; component specs;
   future external sources) via **inbound adapters**.
2. Construct a pure **domain** value (token registry or component AST).
3. Process source-agnostically (resolve, evaluate, validate).
4. Render + persist target artifacts via **outbound adapters**.
5. Consume artifacts in apps/docs/component systems.

## Main outcomes

- deterministic build artifacts
- stable manifest contract for downstream consumers
- two independent, pure domains (tokens + components)
- an extensible adapter model — new sources/targets without core rewrites
- a compiler-enforced hexagonal boundary (see `02-hexagonal-principles.md`)

## 02-hexagonal-principles.md

# 02 — Hexagonal Architecture Principles

## Architectural style

Artx follows a strict **ports-and-adapters** model with **two pure domains**:

- **Domains** (`core/*`): pure business logic and data structures — DTCG tokens
  (`artx-domain-tokens`) and UI component specs (`artx-domain-components`). Zero I/O.
- **Ports** (`ports/*`): trait contracts, split by direction (`inbound`/`outbound`).
- **Inbound adapters** (`adapters/inbound/*`): drivers that read external input
  (files, presets, APIs) and produce domain values.
- **Outbound adapters** (`adapters/outbound/*`): driven adapters that take domain
  values and render/persist them (CSS, code, filesystem).
- **CLI** (`artx-cli`): the composition root — dependency-injects concrete
  adapters into the domain flow at runtime.

## Dependency rules (enforced in Cargo.toml)

These rules keep the hexagon clean and are the acceptance criteria for the
refactor:

1. **Domains depend on nobody outside `core/`.** `artx-domain-tokens` and
   `artx-domain-components` contain pure logic and types only. No adapter, no
   port, no I/O crate may appear in their `[dependencies]`.
2. **Ports depend only on their domain(s).** A port crate imports domain types to
   express them in trait signatures — nothing else.
3. **Adapters depend only on ports** (to implement outbound traits or call
   inbound ones). **Adapters must not depend on each other**, and must not depend
   on `cli`.
4. **CLI depends on everything.** It is the only crate allowed to know concrete
   adapters, binding them to domain ports in DI style.

Direction of the dependency arrows always points **inward** toward the domains.

## Design rules

- Core logic must never read files or make network calls.
- Serialization (`serde`) is an adapter concern, not a domain concern.
- New formats/sources/frameworks are added by writing an adapter that implements
  a port — never by editing a domain.
- Two domains stay independent: tokens do not import components and vice versa.
  Cross-domain composition (e.g. a component consuming resolved tokens) happens
  in the CLI orchestration layer, via ports.

## Key boundary model

After a domain value is constructed (a resolved `TokenRegistry`, or a parsed
component AST), all downstream processing is **source-agnostic**. This keeps
domain computation stable regardless of where the input came from (YAML, JSON,
Figma) or where the output goes (CSS, React, Handlebars).

## Why this matters

- long-term maintainability as the surface grows to component codegen
- testability: each domain and adapter is unit-testable in isolation
- multi-target output from one engine without domain rewrites
- a compiler-enforced architecture — illegal dependencies fail the build

## 03-cli-runtime-flow.md

# 03 — CLI Runtime Flow

The CLI (`artx-cli`) is the composition root. It selects an inbound adapter to
build a domain value, runs the source-agnostic domain pipeline, then selects
outbound adapters to render and persist. Two pipelines share this shape.

## Token pipeline (`artx build`, current)

1. CLI parses command/config (`artx-cli`).
2. An **inbound token adapter** provides token data via `TokenSource`
   (`artx-adapter-tokens-file` for JSON/YAML/resolver, `artx-adapter-tokens-preset`
   for scales).
3. **`artx-domain-tokens`** resolves aliases, evaluates expressions, and processes
   domain handlers.
4. **Outbound render adapters** generate target outputs (`render-css`, `-scss`,
   `-js`, `-json`, `-manifest`, `-storybook`).
5. **`artx-adapter-sink-fs`** writes outputs to the filesystem.

Data flow: `parse → resolve → evaluate → process → render → persist`

## Component pipeline (planned)

1. CLI parses a component command/config.
2. **`artx-adapter-components-json`** reads a spec via `ComponentSpecSource`.
3. **`artx-domain-components`** builds/validates the component AST
   (props, states, slots, variants).
4. **Outbound code adapters** emit framework code (`render-react` → TSX,
   `render-hbs` → Handlebars + Zag.js binder).
5. **`artx-adapter-sink-fs`** writes the generated code.

Data flow: `read spec → build AST → validate → emit code → persist`

## Supported token output formats (current)

- css, scss, js, json, manifest, storybook

## Contract posture

- Manifest output is the stable consumer contract.
- Storybook generation is an implemented renderer, not a one-off script.
- Both pipelines route all I/O through adapters behind ports; the domains stay pure.

## 04-crate-map.md

# 04 — Rust Crate Map

> **Status:** target architecture (hexagonal restructure in progress)
> **Naming grammar:** every crate is `artx-<layer>-<role>-<subject>`.
> Directories group by layer/direction; crate names are globally unique,
> publishable, and greppable (`rg "artx-adapter"` finds every adapter).

## Why this layout

Artx is evolving from a single-domain token engine into a two-domain platform:
it processes **DTCG tokens** _and_ **UI component specifications**, emitting both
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
   - format; outbound role `render`/`sink` + target. No verb/noun mixing.
4. **Ports split by direction, not `source`/`sink`** — `sink` is only one
   outbound port (alongside `render`, `publish`, `report`); `outbound` is the
   accurate umbrella.
5. **Layer-first ordering** — crates sort by architectural layer in listings.

## File-move map (from current → target)

Current single `crates/core` splits into two domains + two port crates; parser
and generator become inbound adapters; renderers become outbound adapters.

| Current path                                                                           | Target crate                                                      |
| -------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| `core/src/model/*` (token, registry, resolved, render, expression_*, value_expression) | `artx-domain-tokens` (`ast`, `resolve`, `expr` modules)           |
| `core/src/domain/{resolver,overrides,naming,format,errors}.rs`                         | `artx-domain-tokens`                                              |
| `core/src/domain/{handler,registry}.rs` + `domain/{typography,colors,spacing}/*`       | `artx-domain-tokens` (domain handlers submodule)                  |
| _(new)_ component AST, props/states/slots                                              | `artx-domain-components`                                          |
| `core/src/ports/source.rs`                                                             | `artx-port-inbound` (`TokenSource`, future `ComponentSpecSource`) |
| `core/src/ports/{renderer,sink,publish,report}.rs`                                     | `artx-port-outbound`                                              |
| `crates/parser/*` (json/yaml/resolver)                                                 | `artx-adapter-tokens-file`                                        |
| `crates/generator/*` (scale, typography)                                               | `artx-adapter-tokens-preset`                                      |
| `crates/renderer/css`                                                                  | `artx-adapter-render-css`                                         |
| `crates/renderer/scss`                                                                 | `artx-adapter-render-scss`                                        |
| `crates/renderer/js`                                                                   | `artx-adapter-render-js`                                          |
| `crates/renderer/json`                                                                 | `artx-adapter-render-json`                                        |
| `crates/renderer/manifest`                                                             | `artx-adapter-render-manifest`                                    |
| `crates/renderer/storybook`                                                            | `artx-adapter-render-storybook`                                   |
| `crates/cli/*`                                                                         | `artx-cli` (composition root — unchanged role)                    |

## Responsibility split

- **domain** crates define the **what** (pure types + computation, zero I/O).
- **ports** crates define the **contracts** (traits only, depend only on domains).
- **adapters** define the **how** (I/O, formats, frameworks; depend only on ports).
- **cli** is the **orchestrator** (depends on everything; wires adapters to ports).

See `02-hexagonal-principles.md` for the enforced dependency rules.

## 05-adapters-and-contracts.md

# 05 — Adapters and Contracts

## Ports (contracts)

Ports are trait-only crates, split by direction and depending only on domains.

**Inbound** (`artx-port-inbound`):

- `TokenSource` — yields a `TokenRegistry` for the token domain.
- `ComponentSpecSource` (planned) — yields a component AST for the component domain.

**Outbound** (`artx-port-outbound`):

- `TokenRenderer` — renders processed tokens to a target format (current).
- `ComponentRenderer` (planned) — emits framework code from a component AST.
- `TokenSink` / `FileSink` — persists rendered artifacts.
- `TokenPublish` / `TokenReport` — publish/report outbound ports (future).

## Inbound adapters

- `artx-adapter-tokens-file` — DTCG JSON/YAML parsing + DTCG 2025.10 resolver
  (file/mode responsive) → `TokenSource`.
- `artx-adapter-tokens-preset` — modular-scale/preset generation → `TokenSource`.
- `artx-adapter-tokens-figma` (planned) — Figma API → `TokenSource`.
- `artx-adapter-components-json` (planned) — component spec JSON → `ComponentSpecSource`.

All inbound paths converge on a pure domain value; downstream processing is
source-agnostic.

## Outbound adapters

- Token renderers: `render-css`, `render-scss`, `render-js`, `render-json`,
  `render-manifest`, `render-storybook`.
- Component code renderers (planned): `render-react` (TSX), `render-hbs`
  (Handlebars + Zag.js binder).
- Persistence: `sink-fs` (filesystem writer).

Adapters never depend on one another — only on ports.

## Stable contracts

- **Manifest schema**: versioned output contract for consumers.
- **Renderer/source traits (ports)**: the extension seam for new targets/sources.
- **CLI config schema**: runtime behavior contract for projects
  (`schemas/config.schema.json`).
- **DTCG 2025.10 resolver**: file/mode responsive input contract
  (`sets` + `modifiers` + `resolutionOrder`).

## Consumer surfaces

- Storybook example consumes generated CSS + manifest data.
- docs app references renderer and manifest behavior.
- component systems can use artifacts without embedding CLI logic.

## Storybook consumer QA controls (example layer)

- Grid overlay and text-box trim controls are consumer-side inspection tools in
  `examples/storybook`.
- They do not change renderer contracts or emitted artifacts.

## Storybook integration baseline (implemented)

- `render-manifest` is a stable contract layer; `render-storybook` is available
  via `--format storybook`.
- Story consumers are manifest-driven; token values are not hardcoded in stories.
- Describe this as current state, not future work.

## 06-sdlc-and-operations.md

# 06 — SDLC and Operations

## Build and validation lifecycle

- local development: `build`, format/lint, targeted tests
- CI: crate build/test gates + Storybook example build verification
- release: npm package workflows + platform binary strategy

## Documentation lifecycle

- architecture docs in `.prompt/codebase-summary.md` are the internal source of truth
- docs app pages are generated/maintained from these scoped references
- context and architecture docs provide consistent LLM task grounding

## Quality principles

- deterministic output generation
- explicit contracts over implicit behavior
- targeted tests at crate boundaries
- no architecture drift between docs, prompts, and implemented behavior

## Change policy

Any change to:

- ports/adapters
- pipeline stages
- output contracts
- CI/release behavior
- **crate topology or the `artx-<layer>-<role>-<subject>` naming convention**

must update the corresponding scoped architecture markdown (`04-crate-map.md`
for topology/naming; `02-hexagonal-principles.md` for dependency rules).

## Hexagonal boundary enforcement

The dependency rules in `02-hexagonal-principles.md` are compiler-enforced through
`Cargo.toml` dependency lists. A pull request that makes a domain crate depend on
an adapter, or one adapter depend on another, is an architecture violation even if
it compiles by accident — reviewers must reject it.

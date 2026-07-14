# Documentation Plan — Artx

> Goal: create professional, technically deep docs for the Rust app (`artx-cli`), the scaffolder (`artx-create`), and the website docs so every source file is explained with examples, rationale, and links to the official technical references.

## 0. Documentation architecture baseline (new)

Documentation is no longer treated as one large linear file.  
Use a **top-level index + scoped markdowns** in `.prompt`:

- top-level index: `.prompt/knowledge/README.md`
- architecture hub: `.prompt/knowledge/architecture/README.md`
- scoped architecture docs:
  - `01-system-overview.md`
  - `02-hexagonal-principles.md`
  - `03-cli-runtime-flow.md`
  - `04-crate-map.md`
  - `05-adapters-and-contracts.md`
  - `06-sdlc-and-operations.md`

This structure is the baseline for:
1. docs app content generation
2. LLM context loading
3. developer onboarding

Rule: keep overview docs short, and push detail into scoped files linked from the index.

## 1. Scope

Document:
- `packages/artx-cli/` Rust workspace
- `packages/artx-create/` TypeScript scaffolder
- `packages/artx-website/src/pages/` public docs pages
- relevant internal docs in `docs/`

Out of scope for the first pass:
- implementation changes
- new features
- refactoring for docs-only prose

### 1.1 Storybook integration (required baseline)

Storybook integration is part of the architecture baseline and is documented in:
- `.prompt/knowledge/architecture/03-cli-runtime-flow.md`
- `.prompt/knowledge/architecture/05-adapters-and-contracts.md`

Document as implemented (not as future work):
- `renderer-manifest` crate (stable manifest contract)
- `renderer-storybook` crate (`--format storybook`, generated `*.stories.tsx`)
- Storybook example pipeline (`examples/storybook/`) with manifest-driven stories
- CI wiring (`artx build` before Storybook build)

When a page references Storybook generation, treat it as **available in current state**.

## 2. Writing standards

Every doc page should follow the same structure:
1. What the file/crate/page does
2. Where it sits in the architecture
3. Public API / inputs / outputs
4. Internal flow
5. Important types, traits, and modules
6. Code example(s)
7. Edge cases / failure modes
8. Related files
9. Official references

Tone:
- precise
- technical
- example-driven
- no marketing language

## 3. Information model

Docs should explain:
- **crates**: workspace boundaries and dependency roles
- **modules**: file-level purpose and internal responsibilities
- **structs**: data shapes and state
- **traits**: ports, contracts, adapter interfaces
- **enums**: command/state variants and branching logic
- **functions**: orchestration and transformation steps
- **error handling**: `anyhow`, domain errors, propagation strategy
- **I/O boundaries**: where filesystem, config, and rendering happen
- **data flow**: parse → resolve → evaluate → process → render → sink

## 4. File coverage matrix

### 4.1 Rust workspace — `packages/artx-cli/`

#### `crates/core/src/`

| File | Docs focus |
|---|---|
| `lib.rs` | crate boundary, hexagonal architecture, exported modules |
| `model/mod.rs` | model namespace and type composition |
| `model/token.rs` | token primitives and token shapes |
| `model/registry.rs` | token registry and lookup/merge behavior |
| `model/resolved.rs` | resolved token representation |
| `model/render.rs` | render projections and output-ready views |
| `model/value_expression.rs` | expression value model |
| `model/expression_parser.rs` | parsing of token expressions |
| `model/expression_eval.rs` | expression evaluation semantics |
| `domain/mod.rs` | domain namespace and handler wiring |
| `domain/errors.rs` | domain-specific error types |
| `domain/format.rs` | expression formatting and numeric/unit logic |
| `domain/handler.rs` | `DomainHandler` trait and processing contract |
| `domain/registry.rs` | domain dispatch and aggregation |
| `domain/naming.rs` | naming conventions and token naming helpers |
| `domain/resolver.rs` | alias resolution and dependency handling |
| `domain/colors/mod.rs` | colors domain entrypoint |
| `domain/colors/models.rs` | color-specific domain models |
| `domain/colors/handler.rs` | color processing logic |
| `domain/spacing/mod.rs` | spacing domain entrypoint |
| `domain/spacing/models.rs` | spacing-specific domain models |
| `domain/spacing/handler.rs` | spacing processing logic |
| `domain/typography/mod.rs` | typography domain entrypoint |
| `domain/typography/models.rs` | typography-specific domain models |
| `domain/typography/handler.rs` | typography processing logic |
| `ports/mod.rs` | port namespace and adapter contracts |
| `ports/source.rs` | `TokenSource` inbound port |
| `ports/renderer.rs` | `TokenRenderer` outbound port |
| `ports/sink.rs` | `TokenSink` sink contract |
| `ports/publish.rs` | publish contract stub / future outbound port |
| `ports/report.rs` | report contract stub / future outbound port |

#### `crates/cli/src/`

| File | Docs focus |
|---|---|
| `main.rs` | CLI entrypoint, command parsing, runtime flow |
| `config.rs` | config schema, migration/backward compatibility, loaders |
| `handlers.rs` | orchestration between CLI, core, renderers, sink |
| `output.rs` | file output, path resolution, output format mapping |
| `commands/mod.rs` | command module organization |
| `commands/build.rs` | build command flow and output generation |
| `commands/clean.rs` | clean command behavior |
| `commands/convert.rs` | convert command flow and adapter use |
| `commands/generate.rs` | generator command behavior |
| `commands/init.rs` | init command and template bootstrap |
| `commands/validate.rs` | validation command and config/domain checks |

#### `crates/parser/src/`

| File | Docs focus |
|---|---|
| `lib.rs` | parser crate role and `TokenSource` implementation |
| `errors.rs` | parser-specific error types |
| `json_parser.rs` | JSON parsing details and DTCG assumptions |
| `yaml_parser.rs` | YAML parsing details and fallback behavior |

#### `crates/generator/src/`

| File | Docs focus |
|---|---|
| `lib.rs` | generator crate role and preset-based generation |
| `scale.rs` | scale generation and ratio logic |
| `typography.rs` | typography token generation |

#### `crates/renderer/*/src/lib.rs`

| File | Docs focus |
|---|---|
| `renderer/css/src/lib.rs` | CSS custom property output |
| `renderer/scss/src/lib.rs` | SCSS variable output |
| `renderer/js/src/lib.rs` | JS module output |
| `renderer/json/src/lib.rs` | JSON output |
| `renderer/manifest/src/lib.rs` | versioned manifest generation and schema contract |
| `renderer/manifest/src/builder.rs` | grouping logic, px conversion, WCAG enrichment |
| `renderer/manifest/src/schema.rs` | manifest data model |
| `renderer/manifest/src/wcag.rs` | WCAG contrast computation internals |
| `renderer/storybook/src/lib.rs` | generated Storybook story output (`.stories.tsx`) |

### 4.2 TypeScript scaffolder — `packages/artx-create/`

| File | Docs focus |
|---|---|
| `src/index.ts` | CLI entry, mode selection, top-level flow |
| `src/prompts.ts` | interactive prompt model and user decisions |
| `src/scaffold.ts` | file creation, overwrite behavior, scaffold execution |
| `src/detector.ts` | framework/package manager detection and defaults |
| `src/templates.ts` | template lookup and template source selection |

### 4.3 Website docs — `packages/artx-website/src/pages/`

| File | Docs focus |
|---|---|
| `index.astro` | homepage overview and entry points |
| `get-started.astro` | onboarding and first-run setup |
| `cli/index.astro` | CLI usage and command reference |
| `schemas.astro` | schema/token config references |
| `foundation/index.astro` | design foundation overview |
| `foundation/colors.astro` | color system documentation |
| `foundation/typography.astro` | typography system documentation |
| `foundation/spacing.astro` | spacing system documentation |

### 4.4 Docs app (Astro/Starlight) — `docs/src/content/docs/`

| File | Docs focus |
|---|---|
| `adapters/manifest-renderer.mdx` | manifest format, schema details, consumer contract |
| `adapters/storybook-renderer.mdx` | story generation output, usage, constraints |
| `adapters/renderer.mdx` | complete renderer matrix including manifest + storybook |
| `cli/output-formats.mdx` | canonical format list (`css/scss/js/json/manifest/storybook`) |
| `cli/commands.mdx` | `build --format` support including manifest/storybook |
| `cli/configuration.mdx` | config examples for manifest/storybook output formats |
| `examples/storybook.mdx` | end-to-end Storybook integration workflow |

### 4.5 Internal docs

| File | Docs focus |
|---|---|
| `docs/README.md` | replace starter content with real project docs |
| `docs/INTERNAL.md` | contributor/internal architecture guide |

## 5. Proposed doc page structure

### 5.1 Rust architecture docs

Create or revise pages to cover:
- workspace overview
- crate-by-crate reference
- CLI command flow
- core model and domain internals
- ports and adapters
- rendering/output pipeline
- config schema
- error model

Each crate page should include:
- module tree
- public types
- key functions
- example call paths
- “why it exists” section
- “how it connects” section

### 5.2 Scaffolder docs

Add docs for:
- CLI modes
- template resolution
- project detection
- scaffolding lifecycle
- output layout
- configuration defaults
- integration vs standalone modes

### 5.3 Website docs

The website should explain:
- how to get started
- command reference
- token foundations
- schema format
- responsive viewport naming
- responsive spacing
- manifest contract and storybook generation

### 5.4 Storybook epic cross-link policy

Whenever docs touch rendering output, include explicit links to:
- `.prompt/knowledge/architecture/03-cli-runtime-flow.md`
- `.prompt/knowledge/architecture/05-adapters-and-contracts.md`
- `docs/src/content/docs/adapters/manifest-renderer.mdx`
- `docs/src/content/docs/adapters/storybook-renderer.mdx`

This keeps architecture, CLI docs, and example docs aligned.

## 6. File-by-file explanation template

For each source file:

### Overview
- purpose
- ownership boundary
- whether it is domain / adapter / UI / docs

### API surface
- structs
- traits
- functions
- constants

### Example
Show a minimal, realistic snippet.

### Technical notes
- ownership / borrowing
- error handling
- trait bounds
- serialization / parsing
- file system interaction

### Related files
- upstream inputs
- downstream consumers

## 7. Rust topics that must be explained

Use short “Reference” callouts where needed for:
- `mod`, `pub`, and crate/module layout
- structs, enums, traits
- `impl` blocks and trait impls
- `Result`, `Option`, `anyhow`, `thiserror`
- iterators and collections
- ownership, borrowing, and lifetimes when relevant
- pattern matching
- `serde` data modeling
- `clap` command parsing
- `nom` parser basics
- workspace crates and path dependencies

## 8. Example code topics to include

Provide examples for:
- parsing a token file
- resolving aliases
- evaluating expressions
- generating typography tokens
- rendering CSS output
- generating manifest output
- generating Storybook stories (`--format storybook`)
- running `artx build`
- creating a new scaffold project
- detecting project type in `artx-create`

## 9. Official references to link

### Rust
- The Rust Book: https://doc.rust-lang.org/book/
- Standard Library: https://doc.rust-lang.org/std/
- Cargo Book: https://doc.rust-lang.org/cargo/
- Rust Reference: https://doc.rust-lang.org/reference/

### Rust crates used here
- clap: https://docs.rs/clap/
- anyhow: https://docs.rs/anyhow/
- thiserror: https://docs.rs/thiserror/
- serde: https://serde.rs/
- nom: https://docs.rs/nom/

### TypeScript / Node
- TypeScript Handbook: https://www.typescriptlang.org/docs/
- Node.js docs: https://nodejs.org/docs/latest/api/
- pnpm docs: https://pnpm.io/

### Astro / Starlight
- Astro docs: https://docs.astro.build/
- Starlight docs: https://starlight.astro.build/

### Design tokens
- DTCG spec: https://www.designtokens.org/

## 10. Delivery order

1. Rust workspace overview
2. `artx-core` deep dive
3. CLI command docs
4. Parser/generator/renderer crate docs
5. `artx-create` docs
6. Storybook epic docs sync (manifest + storybook renderer + examples)
7. Website/docs app pages update
8. Internal docs cleanup

## 11. Acceptance criteria

- every source file above has documentation coverage
- every public type/function is described
- every major flow has an example
- every doc links to at least one official reference where appropriate
- docs explain the hexagonal architecture clearly and consistently
- docs are readable for someone new to Rust and design tokens
- docs do not describe `renderer-storybook` as future work (it is implemented)

## 11.1 Planning hygiene (rolling updates)

- Keep `implementation-tracker.md` aligned with what was completed in the current session.
- Keep `work-queue.md` focused on actionable next slices (top 1–3 items).
- Keep `roadmap.md` explicit for short-term goals; keep long-term intentionally sparse until goals are validated.
- Keep `context.md` and `onboarding.md` concise and current so handoff quality stays high.

## 12. Docs app taxonomy (v1 blueprint)

Use the docs app as a **chapter map + blueprint system**, not as full frozen prose.

### 12.1 Chapter taxonomy

| Chapter | Purpose | Stability |
|---|---|---|
| About Artx | Vision, roadmap, product boundaries, documentation map | Stable |
| Getting Started | First-use onboarding flow (intro/install/quick start) | Stable |
| Build & Operate | CLI usage, configuration, output contracts, operational tasks | Stable core + evolving details |
| Token Authoring | DTCG model, scales, breakpoints, responsive conventions | Stable core + evolving examples |
| Renderer & Consumer Integrations | CSS/SCSS/JS/JSON/Manifest/Storybook and future consumers (e.g. Fractal) | Evolving |
| Examples | End-to-end integration scenarios | Evolving |
| Architecture & Runtime | Hexagonal model, crate boundaries, ports/contracts | Stable |
| Contributing | Development setup, conventions, tests | Stable |

### 12.2 Page blueprint types

Use one blueprint per page:

1. **Stable Spec**: canonical behavior and contracts that should not drift.
2. **Current State**: implementation snapshot with explicit "subject to change" note.
3. **Planned Surface**: intent-level page for upcoming components/integrations.

Every page should start with:
- `Status`: Stable / Current / Planned
- `Last verified`: date
- `Owner`: maintainer area

### 12.3 Rewrite strategy

1. First, lock chapter taxonomy and sidebar grouping.
2. Then, convert existing pages to one of the 3 blueprint types.
3. Expand prose only for stable contract pages.
4. Keep evolving areas concise and link to implementation tracker/work queue.

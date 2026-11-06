# Codebase & Architecture Summary

> Deep architecture reference. For current status/history, see
> [`active-task.md`](./active-task.md); for the condensed onboarding jump-in,
> see [`context.md`](./context.md).

## 1 — System overview

Artx is a Rust-first, standards-based, framework-agnostic platform centered on a
CLI (`artx-cli`). It transforms design inputs into production outputs across two
independent domains:

1. **Design tokens** — ingest DTCG sources/presets/Figma, resolve + evaluate, and
   emit CSS, SCSS, JS, JSON, a versioned manifest, and Storybook stories.
2. **UI components** — ingest component specs and emit framework code
   (React/TSX, Handlebars + Zag.js), driven by the same hexagonal engine.

Core products: `packages/artx-cli` (Rust engine + CLI), `packages/artx-typography`
(modular-scale presets), `packages/artx-create` (TS scaffolder),
`packages/artx-storybook-addons` (shared specimens), `docs-consumer/` +
`docs-developer/` (Astro/Starlight, split by audience — see ADR 0001),
`examples/storybook-*` (consumers), `research-discovery/*` (approach-phase
prototypes, e.g. `components-sandbox`).

Primary lifecycle: **ingest** (inbound adapters) → **construct** a pure domain
value → **process** source-agnostically (resolve, evaluate, validate) → **render +
persist** (outbound adapters) → **consume** in apps/docs/component systems.

Main outcomes: deterministic artifacts, a stable manifest contract, two pure
domains, an extensible adapter model, and a compiler-enforced hexagonal boundary.

**Direction (not yet built, shapes today's design):** ARTX targets a
tech-agnostic design-system compiler. Inbound adapters (Figma, file today)
converge on one DTCG-grounded domain model; outbound renderers turn it into
whatever a consumer needs (CSS today; CSS-in-JS/other JSON shapes planned).
Component generation is meant to grow the same way — one spec/AST compiling
to multiple targets, not one framework hardcoded into the domain. A
Mitosis-style compile approach is one candidate idea for that, not a decided
implementation. See `.prompt/skills.md` ("Vision this project is building
toward") and `.notes/ai-native-vision.md` for the full picture.

## 2 — Hexagonal principles (must preserve)

Strict **ports-and-adapters** with **two pure domains**:

- **Domains** (`crates/domain/*`): pure logic + types, zero I/O, zero external deps.
- **Ports** (`crates/ports/*`): trait contracts, split `inbound`/`outbound`, no implementations.
- **Inbound adapters** (`crates/adapters/inbound/*`): read external input → domain values.
- **Outbound adapters** (`crates/adapters/outbound/*`): domain values → rendered/persisted output.
- **CLI** (`crates/cli`): the sole composition root — DI wires adapters to ports at runtime.

**Dependency rules (compiler-enforced in Cargo.toml):**

1. Domains depend on nobody outside their domain. No adapter/port/IO in their `[dependencies]`.
2. Ports depend only on their domain(s).
3. Adapters depend only on ports. Adapters never depend on each other or on `cli`.
4. CLI depends on everything (the only crate that knows concrete adapters).

Direction of dependency arrows always points inward toward the domains.

Design rules: core never reads files or makes network calls; `serde` is an adapter
concern; new formats/sources/frameworks are added by writing an adapter that
implements a port, never by editing a domain. Two domains stay independent
(tokens never import components and vice versa); cross-domain composition happens
in the CLI via ports.

After a domain value is constructed, all downstream processing is
**source-agnostic** — stable regardless of input origin (YAML/JSON/Figma) or
output target (CSS/React/Handlebars).

**Domain-driven modeling (why the domain code looks the way it does):**
hexagonal architecture is the _structural_ pattern (dependency direction);
domain-driven design is how each domain's _content_ is decided. Each domain
is its own bounded context with its own vocabulary — tokens and components
never share types, and design decisions start from "what domain concept is
this?" before "what port/adapter exposes it?":

- **Tokens domain vocabulary:** `TokenRegistry` (aggregate root), `Token` +
  its value types (`ColorValue`, `DimensionValue`, `TypographyValue`, etc. —
  value objects), and one `DomainHandler` per token category (`ColorsHandler`,
  `SpacingHandler`, `TypographyHandler` — domain services that own that
  category's validation/metadata/derived values).
- **Components domain vocabulary:** `Component`, `Property`, `State`, `Slot`
  — an entirely separate model; it does not reuse or reference token types.
- A new capability becomes a new domain concept first (e.g. a new token
  category → a new `DomainHandler`), not a field or branch bolted onto a
  renderer/adapter to work around a missing domain concept.

## 3 — CLI runtime flow

`artx build` token pipeline: parse config → inbound `TokenSource` adapter builds a
`TokenRegistry` → `artx-domain-tokens` resolves aliases + evaluates expressions +
runs handlers → outbound renderers (`render-css`/`-scss`/`-js`/`-json`/
`-manifest`/`-storybook`) → `sink-fs` persists.

For `source.type: figma`, ingest is **two-stage**: fetch from the live Figma API
(no offline/fixture path exists — a PAT is always required) → normalize into a
`TokenRegistry` (multi-mode collections fan out to one scope-tagged token per
mode; `mode:` selects a static theme) → **materialize on-disk DTCG schema
files** via the outbound `render-dtcg` adapter (`DtcgWriter`) into
`source.figma.tokens_dir` → re-ingest through the same file/resolver path a
hand-authored token set uses, so `figma` and `file` sources share one
breakpoint-resolution mechanism.

The **breakpoint contract** feeds every stage: when the config declares a
`breakpoints` domain, the build ingests it up-front and its registry is the
single source of viewport names + pixel thresholds (fallbacks: the
`settings.breakpoints` file → `source.breakpoints` → `generate.breakpoints`);
a declared viewport axis then canonicalizes names and orders the cascade.

`artx component` pipeline: parse config → `artx-adapter-components-json` reads a
spec → `artx-domain-components` builds/validates the AST → `render-react` (TSX) /
`render-hbs` (Handlebars + Zag.js) → `sink-fs` persists.

Supported token output formats: css, scss, js, json, manifest, storybook.
Manifest is the stable consumer contract; Storybook is manifest-driven.

## 4 — Crate map

Naming grammar: every crate is `artx-<layer>-<role>-<subject>`. Directories group
by layer/direction; names are globally unique, publishable, greppable.

```
crates/
├── cli/                       → artx-cli                          # composition root (bin, DI)
├── domain/
│    ├── tokens/               → artx-domain-tokens                 # DTCG AST, resolution, math, handlers
│    └── components/           → artx-domain-components              # UI component AST (props/states/slots)
├── ports/
│    ├── inbound/              → artx-port-inbound                  # TokenSource, ComponentSpecSource
│    └── outbound/             → artx-port-outbound                 # TokenRenderer, FileSink, ComponentRenderer
└── adapters/
     ├── inbound/
     │    ├── tokens-file/     → artx-adapter-tokens-file           # DTCG JSON/YAML + 2025.10 resolver
     │    ├── tokens-preset/   → artx-adapter-tokens-preset         # scale/preset generation
     │    ├── tokens-scale/    → artx-adapter-tokens-scale          # modular-scale computation
     │    ├── tokens-figma/    → artx-adapter-tokens-figma          # Figma Variables API → tokens
     │    └── components-json/ → artx-adapter-components-json        # spec JSON → component AST
     └── outbound/
          ├── render-css/ render-scss/ render-js/ render-json/
          ├── render-manifest/   → versioned manifest contract
          ├── render-storybook/  → manifest-driven stories
          ├── render-react/      → component AST → TSX
          ├── render-hbs/        → component AST → Handlebars + Zag.js
          ├── render-dtcg/       → DtcgWriter: registry → on-disk DTCG schema files
          └── sink-fs/           → filesystem writer
```

Responsibility split: **domain** = the _what_ (pure types + computation);
**ports** = the _contracts_ (traits only, depend only on domains); **adapters** =
the _how_ (I/O, formats, frameworks; depend only on ports); **cli** = the
_orchestrator_ (depends on everything, wires adapters to ports).

Naming convention: (1) `artx-` prefix on every crate; (2) no redundant `_adapter`
suffix; (3) role noun + trailing tech subject; (4) ports split by direction
(`outbound` is the umbrella over `render`/`sink`/`publish`/`report`); (5)
layer-first ordering.

## 5 — Adapters and contracts

**Inbound ports:** `TokenSource` (→ `TokenRegistry`), `ComponentSpecSource`
(→ component AST).

**Outbound ports:** `TokenRenderer` (tokens → target format), `DtcgWriter`
(registry → on-disk DTCG 2025.10 schema files named after the domain's
`output.filename`: static `<name>.base.json` or responsive
`<name>.<viewport>.json` files + `<name>.resolver.json`, mirroring a
hand-authored set), `ComponentRenderer`
(component AST → framework code), `FileSink` (persist artifacts), plus
`TokenSink`/`TokenPublish`/`TokenReport` stubs.

**Inbound adapters:** `tokens-file` (DTCG JSON/YAML + 2025.10 resolver),
`tokens-preset` / `tokens-scale` (modular-scale generation), `tokens-figma`
(Figma Variables API), `components-json` (spec JSON). All converge on a pure
domain value; downstream is source-agnostic.
The Figma adapter keeps its public `transform::FigmaTransformer` API over private
`transform/foundation/{colors,spacing,typography,breakpoints}.rs` modules. These
own foundation-specific scope/config type mappings and distinct literal
conversions; spacing and breakpoint dimensions reuse shared numeric conversion.
Collection selection, mapping precedence, aliases, naming, and modes remain
shared. Tests are split by responsibility. No collection-name inference or
transformer-selection setting is introduced, and source-independent domain
validation stays outside the adapter. Configured collection names are validated
against API metadata before transformation: missing exact-name matches return a
`FigmaError::MissingCollections` with sorted missing/available names. The failing
domain does not materialize DTCG or write fallback CSS/manifest artifacts. Build
and validate surface this error; the optional breakpoint-contract fallback also
includes the underlying cause in its warning.

**Outbound adapters:** token renderers `render-css`/`-scss`/`-js`/`-json`/
`-manifest`/`-storybook`; DTCG materialization `render-dtcg`; component code
renderers `render-react` (TSX), `render-hbs` (Handlebars + Zag.js); persistence
`sink-fs`. Adapters never depend on one another — only on ports.

**Stable contracts:** manifest schema (versioned consumer contract), renderer/
source traits (the extension seam), CLI config schema
(`schemas/config.schema.json`), and the DTCG 2025.10 resolver (`sets` +
`modifiers` + `resolutionOrder` — the single breakpoint-resolution mechanism).

**Consumer surfaces:** Storybook examples consume generated CSS + manifest data;
the `@raynd/artx-storybook-addons` specimen package (`TypeSpecimen`,
`ColorPalette`, `SpacingScale`) makes types/colors/spacing visible and is
manifest-driven (no hardcoded token values). Grid-overlay and text-box-trim are
consumer-side inspection controls — they don't change renderer contracts.
The Figma example selects only `Color Primitives` at ingestion. Source-agnostic
render projection treats two-part numeric color paths (`cyan.100`) as scale +
shade, preserving unique variable names and grouping shades in the manifest;
existing three-part palettes (`colors.cyan.100`) and named semantic paths are
unchanged. `ColorPalette` reads shade-level `cssVar` metadata, falling back to
token-level `cssVar` for scalar colors such as black/white.

## 6 — SDLC and operations

**Build/validation:** local dev runs `build` + format/lint + targeted tests; CI
runs crate build/test gates plus type-checked Storybook builds for DTCG, Figma
(when its live API secret is available), and modular scale; release runs npm
package workflows + platform binary strategy.

**Documentation:** `.prompt/codebase-summary.md` is the internal source of truth;
`docs-consumer/` (usage) and `docs-developer/` (architecture, ADRs, rustdoc)
pages are maintained from these references; `.prompt/context.md` and
`active-task.md` provide LLM task grounding.

**Quality:** deterministic output, explicit contracts over implicit behavior,
one shared Biome policy for every TypeScript package, targeted tests at crate
boundaries, no architecture drift between docs, prompts, and implemented
behavior.

**Change policy:** any change to ports/adapters, pipeline stages, output
contracts, CI/release behavior, or crate topology / the naming convention must
update this summary + `.prompt/context.md`.

**Boundary enforcement:** the dependency rules in §2 are compiler-enforced via
`Cargo.toml` dependency lists. A domain depending on an adapter (or one adapter
on another) is an architecture violation even if it compiles by accident —
reviewers must reject it.

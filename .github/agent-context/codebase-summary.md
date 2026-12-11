# Codebase & Architecture Summary

> Deep architecture reference. For current status/history, see
> [`active-task.md`](./active-task.md); for the condensed onboarding jump-in,
> see [`context.md`](./context.md).

## 1 — System overview

Gecco (Generative Component Compiler), inspired by the adaptable gecko, is a
Rust-first, standards-based, framework-agnostic platform centered on a
CLI (binary `gecco`; cargo package `gecco-cli` in `packages/gecco-engine`). It transforms design inputs into production outputs across two
independent domains:

1. **Design tokens** — ingest DTCG sources/presets/Figma, resolve + evaluate, and
   emit CSS, SCSS, JS, JSON, a versioned manifest, Storybook stories, and
   layout-stage grid CSS.
2. **UI components** — experimental spec-to-target compilation through a
   separate component application. Token references cross the bounded-context
   boundary through a versioned token-catalog artifact; the component
   application does not depend on token-engine types.

Core products: `packages/gecco-engine` (Rust engine + CLI), `packages/gecco-typography`
(modular-scale presets), `packages/gecco-create` (TS scaffolder),
`packages/gecco-storybook-addons` (shared specimens), `docs-consumer/` +
`docs-developer/` (Astro/Starlight, split by audience — see ADR 0001),
`examples/storybook-*` (consumers), `research-discovery/*` (approach-phase
prototypes, e.g. `components-sandbox`).

Primary lifecycle: **ingest** (inbound adapters) → **construct** a pure domain
value → **process** source-agnostically (resolve, evaluate, validate) → **render +
persist** (outbound adapters) → **consume** in apps/docs/component systems.

Main outcomes: deterministic artifacts, a stable manifest contract, two pure
domains, and an extensible adapter model. Crate separation supports boundary
review; application integration tests now enforce declared dependency policy.
Cargo compilation alone is not architectural enforcement.

**Direction (not yet built, shapes today's design):** GECCO targets a
tech-agnostic design-system compiler. Inbound adapters (Figma, file today)
converge on one DTCG-grounded domain model; outbound renderers turn it into
whatever a consumer needs (CSS today; CSS-in-JS/other JSON shapes planned).
Component generation is meant to grow the same way — one spec/AST compiling
to multiple targets, not one framework hardcoded into the domain. A
Mitosis-style compile approach is one candidate idea for that, not a decided
implementation. See `.github/agent-context/skills.md` ("Vision this project is building
toward") and `.notes/ai-native-vision.md` for the full picture.

## 2 — Hexagonal principles (must preserve)

The intended model is **ports-and-adapters** with two independent domains:

- **Domains** (`crates/domain/*`): domain logic + types, intended to stay
  infrastructure-independent; they already use general-purpose dependencies
  including `serde` and `anyhow`.
- **Application** (`crates/application/*`): `application-tokens`'s
  `build::build_project` owns
  project ordering, contract/viewport policy and generation/render/delivery
  through injected contracts (ADR 0004). `prepare_tokens` sequences alias
  and expression resolution, processing and validation through an injected
  `DomainHandler`. Returns processed data, the pre-handler registry and typed
  warnings; no direct I/O, raw configuration or CLI/adapter dependencies (ADR 0002).
  Owns `TokenLoader` (ADR 0003), generation/renderer-lookup contracts
  and build-report events. `application-components::compile_project` owns
  component spec loading, validation, catalog lookup, target rendering and
  output delivery through component-specific ports.
- **Ports** (`crates/ports/*`): shared contracts; component-specific contracts
  are owned by `application-components`.
- **Inbound adapters** (`crates/adapters/inbound/*`): read external input → domain values.
- **Outbound adapters** (`crates/adapters/outbound/*`): domain values → rendered/persisted output.
- **CLI** (`crates/cli`): composition root and driving adapter for project builds.
  `container/build.rs` maps config to application plans; `commands/build/mod.rs`
  invokes the use case and presents events. `container/commands.rs` composes
  validate/generate/convert/clean dependencies; those commands also delegate
  orchestration to application use cases (ADR 0005).

**Dependency guardrails (review against Cargo.toml and actual call paths):**

1. Domains must not depend on application, ports, adapters or infrastructure;
   they do have general-purpose external dependencies. `domain-components`
   has a narrow `schemars` exception to derive the versioned component JSON
   Schema from the canonical model.
2. Ports depend only on explicitly allowed domain and port contracts, not
   adapters.
3. Adapters have crate-specific dependency allow-lists. Source/target adapters
   may depend on the application contract they implement; token domain
   renderers reuse shared format renderers, and component targets reuse
   `render-component-css`. No adapter depends on `cli`.
4. Applications depend only on their own domain and explicit driven contracts;
   they cannot depend on another application, CLI or concrete adapters.
5. CLI composes concrete adapters and presents events. Project/output
   orchestration for all five token commands is in the application.
   Initialization stays outer scaffolding. Component generation is
   experimental; its orchestration and artifact boundary are implemented.

The dependency policy is checked against explicit Cargo normal/build
allow-lists by `application/tokens/tests/architecture.rs`, including
optional/target edges, negative application-coupling cases and an inner
external-library allow-list; dev-only dependencies are separate.
`TokenSource` lives in the current `inbound` crate, but as a
source contract used to retrieve data it is driven in conventional hexagonal
terminology. Distinguish code dependencies from runtime data flow.

Design rules: core should not read files or make network calls; new
formats/sources/frameworks should use adapters implementing ports where the
existing contracts suffice. Two domains stay independent
(tokens never import components and vice versa); cross-domain data exchange is
through the neutral `token-catalog` contract, composed by the CLI.

**Outbound rendering is organized per domain (decided):** every token domain has a
dedicated renderer crate implementing `TokenRenderer` for _that_ domain's "how"
(`render-colors`, `render-typography`, `render-spacing`, `render-layout-stage`).
Domain renderers delegate raw syntax output to the shared _format_ renderer crates
(`render-css`/`-scss`/`-js` — the only permitted adapter → adapter dependency), so
format concerns are reused, not duplicated. Simple domains stay thin key-value
delegations (e.g. `render-colors` today), and the domain renderer is the unit where
domain-specific rendering business logic accumulates as it grows (contrast grouping,
grid-container structure); shared format renderers and `render-manifest` remain
domain-agnostic. This keeps each domain's output concerns local, flexible,
scalable, and clean — instead of one mega-renderer special-casing every domain.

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

`gecco build` token pipeline: parse config → compose `BuildProject` → call
application `build_project` → generation/contract/viewport policy → ingest builds a
`TokenRegistry` → `application-tokens::prepare_tokens` sequences token-domain
resolution + expression evaluation + injected handlers → outbound renderers
(shared `render-css`/`-scss`/`-js`/`-json`,
per-domain `render-colors`/`-typography`/`-spacing`/`-layout-stage`,
`render-manifest`/`-storybook`) → `sink-fs` persists. The container registers
domain renderers under both `domain|format` keys (e.g. `colors|css`) and bare
names; today the build resolves by **bare** format name (open item: wire
domain-aware selection — see `active-task.md`).
`Container::token_loader` selects a configured `FileTokenLoader`, or a
`MaterializedTokenLoader` wrapping `FigmaTokenLoader` and an injected
`DtcgWriter`. Build and breakpoint ingestion call the application-owned port;
file/resolver/fetch details reside in the adapters. Payload parsing still uses
`TokenSource`. Validation retains its non-materializing Figma path.
The application streams `BuildEvent`s; the CLI owns formatting, quiet filtering
and elapsed-time presentation. Project/axis warnings still survive quiet mode;
handler/threshold warnings do not. Preparation also returns typed warnings.
Legacy fail-open behavior remains a compatibility policy, not the intended final
error policy. `TokenGenerator` runs before breakpoint reads; the scale adapter
owns configuration/serialization. The viewport contract loads through `TokenLoader`;
validation uses non-materializing `ValidationSource`. Formats are validated one at a time; later failures leave
earlier writes intact.

For `source.type: figma`, ingest is **two-stage**: fetch from the live Figma API
(no offline/fixture path exists — a PAT is always required) → normalize into a
`TokenRegistry` (multi-mode collections fan out to one scope-tagged token per
mode; `mode:` selects a static theme) → **materialize on-disk DTCG schema
files** via the outbound `render-dtcg` adapter (`DtcgWriter`) into
`source.figma.tokens_dir` → re-ingest through the same file/resolver path a
hand-authored token set uses, so `figma` and `file` sources share one
breakpoint-resolution mechanism. The file adapter's materializing loader imports
neither Figma nor the concrete DTCG writer. Shared filenames live in
`port-outbound::dtcg`, re-exported by the writer for compatibility.

The **viewport contract** feeds every responsive stage. The build ingests
`domains.viewports` first, resolves aliases/expressions and constructs the token
domain's `ViewportContract`: static `viewport.<name>` dimension tokens,
lowercase identifiers, distinct non-negative finite px widths, and one `0px`
base. Widths determine order. Unknown responsive scopes and invalid/unavailable
contracts fail. Static-only projects may omit it. No configured axes, alias maps,
mode translations or threshold fallbacks remain (ADR 0006).

`gecco component` pipeline (experimental): spec JSON →
`adapter-components-json` (implements the component application's
`ComponentSpecLoader`) → validation and orchestration through
`application-components::compile_project` → token lookup from the neutral,
versioned `token-catalog/1` artifact via `TokenCatalogSource` →
`compile_component` and canonical IR (`CompiledComponent`) →
target-specific `ComponentRenderer` (React/TSX, Handlebars or native HTML) →
`port-artifacts::FileSink`. Target renderers share the
`render-component-css` adapter. The token compiler emits catalog artifacts
with `--format catalog`; component `--token-catalog` accepts a file or
directory, and `--viewport` selects responsive values. This boundary does not
make component generation a production feature. `gecco/component-spec/1` is
a Rust/Serde model with domain validation and a generated JSON Schema at
`contracts/component-spec/v1.schema.json`; strict source loading validates
against it recursively (ADR 0008).

Supported token output formats: css, scss, js, json, manifest, storybook,
catalog, layout-stage.
Manifest is the stable consumer contract; Storybook is manifest-driven.

## 4 — Crate map

Naming grammar: every crate is `<layer>-<role>-<subject>`. Directories group
by layer/direction; names are globally unique, publishable, greppable.

```
crates/
├── cli/                       → gecco-cli                          # composition root (bin, DI)
├── application/tokens/        → application-tokens            # project build + preparation + driven contracts
├── application/components/    → application-components        # component compiler use case + ports
├── domain/
│    ├── tokens/               → domain-tokens                 # DTCG AST, resolution, math, handlers
│    └── components/           → domain-components              # UI component AST (props/states/slots)
├── ports/
│    ├── inbound/              → port-inbound                  # TokenSource payload parser
│    ├── outbound/             → port-outbound                 # TokenRenderer, DtcgWriter
│    ├── artifacts/            → port-artifacts                # shared artifact contracts
├── contracts/
│    └── token-catalog/        → token-catalog                 # versioned token/component handoff
├── adapters/
     ├── inbound/
     │    ├── tokens-file/     → adapter-tokens-file           # DTCG JSON/YAML + 2025.10 resolver
     │    ├── tokens-preset/   → adapter-tokens-preset         # scale/preset generation
     │    ├── tokens-scale/    → adapter-tokens-scale          # modular-scale computation
     │    └── tokens-figma/    → adapter-tokens-figma          # Figma Variables API → tokens
     ├── spec-sources/
     │    └── components-json/ → adapter-components-json       # spec JSON → domain Components
     ├── resolvers/
     │    └── token-catalog-source → adapter-token-catalog-source # catalog file/directory adapter
     ├── renderers/
     │    ├── token-output/    → shared token formats + render-dtcg + render-token-catalog
     │    ├── tokens/          → render-colors/-typography/-spacing/-layout-stage (per-domain "how")
     │    ├── component-target/ → React, Handlebars and native HTML renderers
     │    └── component-css/   → render-component-css (shared target-independent companion CSS)
     └── sinks/
          └── sink-fs/         → filesystem writer
```

Responsibility split: **domain** = the _what_ (pure types + computation);
**application** = use-case sequencing and its driven contracts; **adapters** =
the _how_ (I/O, formats, frameworks; depend only on ports, except per-domain
renderers which may also use the shared format-renderer crates); **cli** = the
_orchestrator_ (depends on everything, wires adapters to ports).

Naming convention: (1) private workspace crates use brand-neutral layer/role
names (`domain-tokens`, `application-tokens`, `adapter-render-css`); only the
distributable CLI retains its product name; (2) no redundant `_adapter`
Role noun + trailing tech subject — for renderers the subject is either
an output format (`render-css`), a token domain (`render-colors`; compound for
`render-layout-stage`), or a component target (`render-react`); the
`component-css` group holds the shared, target-independent companion CSS that
every component target delegates to (the one permitted renderer-to-renderer
direction, like the per-domain token renderers → format renderers);
(4) ports split by direction (`outbound` is the umbrella over `render`/`sink`/
`publish`/`report`); (5) layer-first ordering.

## 5 — Adapters and contracts

`TokenSource` in `port-inbound` is the token payload parser. Token build
retrieval is the application-owned `TokenLoader` port. `port-outbound` owns
token render and DTCG-writing contracts; `port-artifacts` owns shared
`FileSink`, removal and directory-probe contracts. The component application's
ports own spec loading, token-catalog retrieval/resolution and target render
contracts. It uses the neutral, versioned `token-catalog` data contract rather
than importing token-domain types.

**Inbound adapters:** `tokens-file` (DTCG JSON/YAML + 2025.10 resolver),
`tokens-preset` / `tokens-scale` (modular-scale generation), `tokens-figma`
(Figma Variables API), and `components-json` (component spec loader for
`gecco/component-spec/1`). `token-catalog-source` loads and merges catalog files
for the component compiler. All _token_ sources converge on a pure domain
value; downstream is source-agnostic.
The Figma adapter keeps its public `transform::FigmaTransformer` API over private
`transform/foundation/{colors,spacing,typography,viewports}.rs` modules. These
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

**Outbound adapters (two-tier rendering):** token rendering splits into shared
_format_ renderers (`render-css`/`-scss`/`-js`/`-json` — domain-agnostic syntax
output over `ProcessedTokens`) and per-domain renderers (`render-colors`/
`-typography`/`-spacing`/`-layout-stage`) that own each domain's "how": they
delegate raw output to the shared format renderers (the only permitted adapter →
adapter dependency) and are the unit where domain-specific rendering logic
accumulates as domains grow — colors/typography/spacing are thin key-value
delegations today, and `render-layout-stage` is a css/scss-only delegation of
the same kind (the seam for future grid-specific rendering logic).
`render-manifest` is a thin, domain-agnostic serializer (its former `wcag`
contrast module was removed; accessibility now belongs to the colors domain —
`ColorToken.accessibility`). DTCG materialization `render-dtcg`; component
targets `render-react` (TSX), `render-hbs` (Handlebars) and `render-native-html`
emit target output from the compiled IR (experimental Button compiler; prior
output defects fixed) and share companion CSS with the `render-component-css`
adapter; persistence `sink-fs`. No adapter → adapter dependency exists outside
the renderer → shared-renderer edges (per-domain token renderers → format
renderers; component targets → `render-component-css`).

**Stable contracts:** manifest schema (versioned consumer contract), renderer/
source traits (the extension seam), CLI config schema
(`schemas/config.schema.json`), and the DTCG 2025.10 resolver (`sets` +
`modifiers` + `resolutionOrder` — the single breakpoint-resolution mechanism).

**Consumer surfaces:** Storybook examples consume generated CSS + manifest data;
the `@raynd/gecco-storybook-addons` specimen package (`TypeSpecimen`,
`ColorPalette`, `SpacingScale`, `StageSpecimen`, `ViewportSpecimen`) makes
types/colors/spacing/layout stage and the viewport contract visible and is
manifest-driven (no hardcoded token values). `Foundation/Viewports/Contract`
exists in all three examples, showing minimum widths, exclusive next-range
boundaries and CSS activation. It reuses the shared viewport provider for active
row highlighting and iframe dimensions. Grid-overlay and text-box-trim are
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

**Documentation:** `.github/agent-context/codebase-summary.md` is the internal source of truth;
`docs-consumer/` (usage) and `docs-developer/` (architecture, ADRs, rustdoc)
pages are maintained from these references; `.github/agent-context/context.md` and
`active-task.md` provide LLM task grounding.

**Quality:** deterministic output, explicit contracts over implicit behavior,
one shared Biome policy for every TypeScript package, targeted tests at crate
boundaries, no architecture drift between docs, prompts, and implemented
behavior.

**Change policy:** any change to ports/adapters, pipeline stages, output
contracts, CI/release behavior, or crate topology / the naming convention must
update this summary + `.github/agent-context/context.md`.

**Boundary enforcement:** `application/tokens/tests/architecture.rs` enforces
declared normal/build edges in the existing Cargo test CI, with negative-policy
cases and a lexical concrete-adapter guard on the CLI build module. This is not
a proof of every runtime call or standard-library I/O boundary; inspect those
as well. The DTCG writer's file-reader dev dependency remains legitimate.

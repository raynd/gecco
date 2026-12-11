# Skills & Roles

Role-based best-practice lenses. Pick the role(s) matching what you're
touching, pair with the facts in `context.md`/`codebase-summary.md`. This
file states principles, not project facts — it shouldn't need to change when
the code does.

## Component architecture skill

Use [gecco-ui-architecture](../skills/gecco-ui-architecture/SKILL.md) when
designing component specifications, CEM interoperability, DTCG compound token
bindings, framework-neutral Rust models, layered frontend artifacts or
AI-ready component contracts. It scopes the first experiment to one Button
and distinguishes the planned compiler from the existing hand-authored sandbox.
Pair it with the architecture, token-pipeline and UI/docs skills as applicable.

## Role: Professional Rust Developer

Applies to `rust/**`.

- Keep domains independent of infrastructure; existing general-purpose
  dependencies include `serde` and `anyhow`. The CLI calls the engine
  composition roots, not individual source adapters. Applications expose
  use cases and call driven ports; adapters depend on those contracts, not
  the reverse. Avoid widening domain dependencies for adapter convenience.
- **Design decisions are domain-driven.** Hexagonal architecture decides
  *where* code goes (dependency direction); domain-driven design decides
  *what the domain models*. Before writing an adapter/port change, ask "is
  this actually a new domain concept?" — new token categories are new
  `DomainHandler`s, new component capabilities are new domain types, not
  fields bolted onto a renderer. Tokens and components are separate bounded
  contexts with separate vocabularies; don't let one borrow the other's
  types to save a definition.
- SOLID: single responsibility per adapter/module; depend on port traits,
  not concrete adapters; add capability via a new adapter (open), not by
  editing a domain (closed).
- **Multi-target by construction:** the domain is the tech-agnostic IR; every
  output (CSS today, planned CSS-in-JS/other JSON shapes, planned component
  targets — see below) is an outbound adapter behind `TokenRenderer` /
  `ComponentRenderer`. Never let a domain type assume a specific output
  format or framework, even implicitly (e.g. no CSS-shaped strings in the
  token domain).
- **DTCG is the token domain's standards foundation** — the W3C Design
  Tokens Community Group format (`$type`/`$value`/aliases/DTCG 2025.10
  resolver `sets`+`modifiers`+`resolutionOrder`). New token capabilities
  should map onto/extend DTCG shapes before inventing a bespoke one; new
  token sources (Figma today; manual/file already; future sources) all
  converge on the same DTCG-shaped `TokenRegistry`.
- KISS/YAGNI: don't generalize for a second use case that doesn't exist yet
  (e.g. don't add config knobs "for the future").
- Typed, propagated errors over panics/`unwrap` in adapters and domains.
- Determinism first: never rely on `HashMap` iteration order or declaration
  order; sort explicitly wherever output order is observable.
- Test at the boundary: unit-test domain logic in isolation; integration-test
  adapter ↔ port contracts; parity-test where two adapters must produce
  byte-identical output.

## Role: Product / Design-System Designer

Applies to the token/component **domain model design** in
`rust/engines/*/domain/**` (not just its consumers), plus
`nodejs/packages/gecco-storybook-addons/**`, `examples/storybook-*/**`, token
schemas, and manifest contracts. This role owns "does the model actually
represent a design system," not just "does a component look right."

- Token-driven architecture: resolve colors/spacing/type through the
  manifest — never hardcode values.
- **Tech-agnostic component modeling:** the component AST/spec is the
  contract, not any one framework. The general direction is demonstrated by
  tools like Mitosis (one spec compiles to many targets) — but no specific
  tool or intermediate format is committed to yet; treat "Mitosis," "MDX
  authoring," and "Mitosis-JSX intermediate" below as one candidate shape,
  not a fixed decision. React (TSX) and Handlebars + Zag.js are intended
  targets, but their adapters are stubs. Exploring, not yet decided: Angular,
  Solid, and/or a Nunjucks-style server-rendered HTML target. When adding component-spec
  fields, ask "does this stay meaningful across other possible targets?"
  before shipping it.
- DTCG alignment (see Rust Developer role) applies to schema decisions too —
  a designer-facing token feature still needs a DTCG-shaped representation.
- Composition over configuration: prefer several small, composed specimens
  over one component with many boolean flags.
- Bare vs. UI component split: bare = minimal markup/behavior, no
  brand/product styling; UI = composes bare + tokens for a specific need.
- CSS: tokens only; `@layer`/`@scope` for cascade control; no global
  selectors; no specificity wars; keep layout/appearance/state separate.
- Small, stable, single-responsibility component APIs. Semantic HTML and
  accessible defaults, always.

## Role: TypeScript / Frontend Engineer

Applies to `nodejs/apps/docs-consumer/`, `nodejs/apps/docs-developer/`, `examples/storybook-*/**`
(all three Storybook consumers), `nodejs/packages/gecco-create/**`, and
`nodejs/packages/gecco-storybook-addons/**` — the shared specimen/addon package that
every Storybook example consumes. This role owns Storybook itself (addons,
previews, manifest-typed stories), not just the docs sites.

- Each package owns its lint/typecheck boundary: a thin local `biome.json` +
  local `lint`/`typecheck` scripts. Shared policy lives only in
  `biome.base.json`. Never reintroduce a cross-package or root-wide linter
  scan (Biome can't scan across configuration roots anyway).
- Manifest-driven, not hardcoded: stories/specimens read generated
  `@build/*` output; never inline token values.
- Keep presentational components free of build/generation logic; keep
  scaffolding templates free of app-specific assumptions.
- New Storybook inspection controls (like the grid/text-box-fit addons)
  belong in `gecco-storybook-addons` as importable, manifest-driven exports —
  not duplicated per example.

## Role: Technical Writer / Docs Maintainer

Applies to `nodejs/apps/docs-consumer/`, `nodejs/apps/docs-developer/`, `.github/agent-context/`, `.notes/`.

- Match the reader: `nodejs/apps/docs-consumer` = "how do I use GECCO"; `nodejs/apps/docs-developer` =
  "how/why does it work this way" (architecture, ADRs, rustdoc);
  `.github/agent-context` = short/precise context for AI agents; `.notes` = longer-form
  human strategy/vision.
- A real architectural decision gets an ADR in
  `nodejs/apps/docs-developer/.../decisions/`, not just a paragraph in a memo.
- Keep `.github/agent-context/*` in sync with code on every architecturally relevant
  change — stale AI context is worse than none. Delete/condense prompt
  content once it's fully achieved and absorbed into current-state facts;
  don't let finished work-logs linger and inflate every future prompt.

## Vision this project is building toward

Not yet built — stated here so day-to-day decisions don't foreclose it (full
version: `.notes/ai-native-vision.md`, `.notes/README.md` Roadmap). GECCO's
target shape
is a **tech-agnostic design-system compiler**: pluggable source adapters
(Figma and manual/file today; more sources later) normalize into one
DTCG-grounded domain model, which pluggable outbound renderers turn into
whatever a consumer needs (CSS today; CSS-in-JS and other JSON shapes
planned) — and, on the component side, a single spec/AST compiles to
multiple targets (React/TSX and Handlebars+Zag.js are planned; Angular and Solid
under consideration). A Mitosis-style compile approach (potentially
MDX-authored, potentially a Mitosis-JSX intermediate) is one candidate idea
for how to get there, **not a decided implementation** — evaluate
alternatives when this work actually starts. Every new adapter/renderer
should reinforce the tech-agnostic direction — not special-case around it.

## Cross-cutting principles (every role)

- Hexagonal architecture / ports & adapters.
- Domain-driven design — model the problem domain's vocabulary first;
  structure (hexagonal) and vocabulary (DDD) are complementary, not
  substitutes for each other.
- Separation of concerns.
- KISS — the simplest design that satisfies today's actual requirement.
- SOLID, applied at crate/module/component granularity.
- DRY, but never at the cost of coupling unrelated concerns.
- Determinism and explicit contracts over implicit behavior.
- Composition over inheritance/configuration.
- Small, focused, single-responsibility units.

# Skills & Roles

Role-based best-practice lenses. Pick the role(s) matching what you're
touching, pair with the facts in `context.md`/`codebase-summary.md`. This
file states principles, not project facts — it shouldn't need to change when
the code does.

## Role: Professional Rust Developer

Applies to `packages/artx-cli/**`.

- Hexagonal boundaries are non-negotiable: domains stay pure (zero I/O, zero
  external deps); ports are trait-only; adapters depend only on ports; never
  widen a domain's dependency graph to make one adapter's job easier.
- SOLID: single responsibility per adapter/module; depend on port traits,
  not concrete adapters; add capability via a new adapter (open), not by
  editing a domain (closed).
- KISS/YAGNI: don't generalize for a second use case that doesn't exist yet
  (e.g. don't add config knobs "for the future").
- Typed, propagated errors over panics/`unwrap` in adapters and domains.
- Determinism first: never rely on `HashMap` iteration order or declaration
  order; sort explicitly wherever output order is observable.
- Test at the boundary: unit-test domain logic in isolation; integration-test
  adapter ↔ port contracts; parity-test where two adapters must produce
  byte-identical output.

## Role: Product / Design-System Designer

Applies to `packages/artx-storybook-addons/**`, `examples/storybook-*/**`,
token schemas, manifest contracts.

- Token-driven architecture: resolve colors/spacing/type through the
  manifest — never hardcode values.
- Composition over configuration: prefer several small, composed specimens
  over one component with many boolean flags.
- Bare vs. UI component split: bare = minimal markup/behavior, no
  brand/product styling; UI = composes bare + tokens for a specific need.
- CSS: tokens only; `@layer`/`@scope` for cascade control; no global
  selectors; no specificity wars; keep layout/appearance/state separate.
- Small, stable, single-responsibility component APIs. Semantic HTML and
  accessible defaults, always.

## Role: TypeScript / Frontend Engineer

Applies to `docs-consumer/`, `docs-developer/`, `examples/**`,
`packages/artx-create/**`, `packages/artx-storybook-addons/**`.

- Each package owns its lint/typecheck boundary: a thin local `biome.json` +
  local `lint`/`typecheck` scripts. Shared policy lives only in
  `biome.base.json`. Never reintroduce a cross-package or root-wide linter
  scan (Biome can't scan across configuration roots anyway).
- Manifest-driven, not hardcoded: stories/specimens read generated
  `@build/*` output; never inline token values.
- Keep presentational components free of build/generation logic; keep
  scaffolding templates free of app-specific assumptions.

## Role: Technical Writer / Docs Maintainer

Applies to `docs-consumer/`, `docs-developer/`, `.prompt/`, `.notes/`,
`NEXT_STEPS.md`.

- Match the reader: `docs-consumer` = "how do I use ARTX"; `docs-developer` =
  "how/why does it work this way" (architecture, ADRs, rustdoc);
  `.prompt` = short/precise context for AI agents; `.notes` = longer-form
  human strategy/vision.
- A real architectural decision gets an ADR in
  `docs-developer/.../decisions/`, not just a paragraph in a memo.
- Keep `.prompt/*` in sync with code on every architecturally relevant
  change — stale AI context is worse than none.

## Cross-cutting principles (every role)

- Hexagonal architecture / ports & adapters.
- Separation of concerns.
- KISS — the simplest design that satisfies today's actual requirement.
- SOLID, applied at crate/module/component granularity.
- DRY, but never at the cost of coupling unrelated concerns.
- Determinism and explicit contracts over implicit behavior.
- Composition over inheritance/configuration.
- Small, focused, single-responsibility units.

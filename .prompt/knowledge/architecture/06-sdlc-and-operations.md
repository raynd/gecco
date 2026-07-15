# 06 — SDLC and Operations

## Build and validation lifecycle

- local development: `build`, format/lint, targeted tests
- CI: crate build/test gates + Storybook example build verification
- release: npm package workflows + platform binary strategy

## Documentation lifecycle

- architecture docs in `.prompt/knowledge/architecture/*` are the internal source of truth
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

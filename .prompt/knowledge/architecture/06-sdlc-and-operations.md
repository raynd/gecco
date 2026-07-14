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

must update the corresponding scoped architecture markdown.

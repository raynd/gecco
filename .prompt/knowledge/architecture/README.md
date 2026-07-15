# Artx Architecture — High-Level Index

Use this document as the **entrypoint**. It links to scoped architecture docs.

## Why this structure

Architecture knowledge is split into small, resilient markdowns so it can be reused for:
- docs app authoring
- LLM task context
- developer technical onboarding

## Architecture map

1. **System overview** (two domains: tokens + components)
   [`01-system-overview.md`](./01-system-overview.md)

2. **Hexagonal architecture principles** (dependency rules)
   [`02-hexagonal-principles.md`](./02-hexagonal-principles.md)

3. **CLI runtime flow** (token pipeline + component pipeline)
   [`03-cli-runtime-flow.md`](./03-cli-runtime-flow.md)

4. **Rust crate map, naming convention, and file-move map**
   [`04-crate-map.md`](./04-crate-map.md)

5. **Adapters, contracts, and stable boundaries**
   [`05-adapters-and-contracts.md`](./05-adapters-and-contracts.md)

6. **SDLC, quality gates, and operations**
   [`06-sdlc-and-operations.md`](./06-sdlc-and-operations.md)


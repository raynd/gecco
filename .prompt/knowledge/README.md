# `.prompt` Documentation Architecture

This folder is the **authoritative internal knowledge layer** for Artx.

It is structured for three parallel consumers:
1. **Docs app generation** (source material for formal documentation pages)
2. **LLM context loading** (stable, scoped references for prompt injection into tasks)
3. **Developer onboarding** (high-level overview first, deep dives on demand)

## Navigation

### High-level vision
- [`product-vision.md`](./product-vision.md)

### Architecture hub (top-level → scoped detail docs)
- [`architecture/README.md`](./architecture/README.md)
- [`architecture/01-system-overview.md`](./architecture/01-system-overview.md)
- [`architecture/02-hexagonal-principles.md`](./architecture/02-hexagonal-principles.md)
- [`architecture/03-cli-runtime-flow.md`](./architecture/03-cli-runtime-flow.md)
- [`architecture/04-crate-map.md`](./architecture/04-crate-map.md)
- [`architecture/05-adapters-and-contracts.md`](./architecture/05-adapters-and-contracts.md)
- [`architecture/06-sdlc-and-operations.md`](./architecture/06-sdlc-and-operations.md)

### Execution plans
- [`plans/README.md`](./plans/README.md)
- [`plans/plan-documentation.md`](./plans/plan-documentation.md)
- [`plans/test-plan.md`](./plans/test-plan.md)

### Runtime context for model onboarding
- [`../onboarding.md`](../onboarding.md)
- [`../context.md`](../context.md)

## Maintenance rules

- Keep **high-level docs short** and link to scoped docs for details.
- Prefer **one topic per file** over “mega-docs”.
- Update architecture docs when changing:
  - ports/adapters
  - domain flow
  - output contracts
  - CI/release behavior
- Treat these files as **living system docs**, not one-time plans.

## Redundancy control (single-source ownership)

- **Vision/intent** lives in `product-vision.md`.
- **Architecture facts** live in `architecture/*`.
- **Execution status and steps** live in `plans/*`.
- **Model quick-start** lives in `../onboarding.md`.
- `../context.md` should stay concise and link out rather than duplicate deep details.

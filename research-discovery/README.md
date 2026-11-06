# Research & discovery

This folder holds prototypes from the approach phase. Each one tests an idea before it becomes part of the CLI, a package, or a consumer example. Expect APIs and values to change. Nothing here is published or documented as supported.

Each prototype is its own isolated pnpm project, just like the projects in `examples/`. Prototypes are excluded from the root workspace and the root Biome config. CI still lints, type-checks, tests, and builds them.

| Prototype | Purpose |
| --- | --- |
| [`components-sandbox`](./components-sandbox) | Token-driven Button component suite: `@layer`/`@scope` CSS, a vanilla state machine, and micro-components |

When an approach is validated, promote it. For example, it could move into `packages/`, become a CLI render target, or become an `examples/` consumer.

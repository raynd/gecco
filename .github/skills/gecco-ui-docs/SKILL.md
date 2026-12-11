---
name: gecco-ui-docs
description: Build or review Gecco UI components, Storybook specimens, frontend examples, or consumer and developer documentation.
---

# Gecco UI and documentation

1. Identify the audience and surface: `nodejs/apps/docs-consumer` explains usage;
   `nodejs/apps/docs-developer` explains architecture; `nodejs/apps/components-sandbox`
   is a prototype; Storybook examples consume generated artifacts.
2. Use semantic HTML, accessible interaction and token-driven styling. Prefer
   small composable components, scoped styles, and existing conventions over
   prop-heavy abstractions. Respect keyboard, focus, disabled and loading states.
3. Use generated tokens and manifests where the surface expects them. Do not
   present the research Button prototype, component generation, Penpot or
   agentic APIs as finished features.
4. Run the affected package's own lint, typecheck, tests and build when
   applicable. Standalone examples have their own pnpm projects; build generated
   prerequisites first. Inspect scripts before running a build that can write
   tracked files, particularly live Figma materialization.
5. For docs changes, follow existing Starlight patterns and verify factual
   claims against implementation. Update directly related documentation when
   behavior changes.

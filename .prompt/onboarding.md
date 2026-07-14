# AI Onboarding (Fast Jump-In)

Read in this order:
1. `.prompt/context.md`
2. `.prompt/knowledge/README.md`
3. `.prompt/knowledge/architecture/03-cli-runtime-flow.md`
4. `.prompt/knowledge/architecture/05-adapters-and-contracts.md`
5. `.prompt/knowledge/plans/implementation-tracker.md`

## Current baseline

- Core product: `packages/artx-cli` (Rust, hexagonal architecture)
- Implemented output formats: `css`, `scss`, `js`, `json`, `manifest`, `storybook`
- Storybook pipeline is implemented and treated as current state

## Current short-term focus

- Shared bare overlay primitives and composition-based UI surfaces:
  - dialog bar
  - modal
  - cookie disclaimer
  - confirm dialog

## Skills

- A `ui-components` skill is available in this environment and should be used for
  UI/design-system/component architecture work.
- If Zed provides additional configured skills, treat them as active context when loaded.
- Do not add a repository-local `skills.md`; skills are managed externally (Zed/editor/runtime configuration).

## Guardrails

- Do not describe `renderer-storybook` as future work
- Preserve manifest-first contract semantics
- Prefer scoped doc updates over adding broad duplicated prose

## First files to inspect for code changes

- `packages/artx-cli/crates/cli/src/output.rs`
- `packages/artx-cli/crates/cli/src/main.rs`
- `packages/artx-cli/crates/renderer/manifest/src/lib.rs`
- `packages/artx-cli/crates/renderer/storybook/src/lib.rs`

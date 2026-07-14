# Artx Test Plan

> Goal: define the minimum testing discipline for every change to Artx so we catch regressions in the CLI, scaffolder, schemas, configs, examples, and docs before changes are considered done.

## 1. Testing principles

1. Every code or content change must map to at least one automated check.
2. Prefer the smallest targeted test first, then widen to a smoke suite when the change touches shared behavior.
3. Config, schema, and example changes are product changes, not documentation-only changes.
4. If a change deletes behavior, the test plan must confirm the deletion is intentional and does not break downstream consumers.
5. No page, schema, example, or scaffold template is “done” until its corresponding build or validation path passes.

## 2. Test layers

### 2.1 Smoke tests

Smoke tests are the broad “the system still works” checks.

Run these after shared runtime changes, schema changes, renderer changes, or example updates:

- `cd packages/artx-cli && cargo test --workspace`
- `cd docs && pnpm build`
- `cd packages/artx-create && pnpm build`
- `pnpm build` from the repo root when the change touches multiple packages or release wiring

Smoke tests should cover:

- CLI command wiring
- parser/resolver/renderer integration
- output path resolution
- manifest/storybook output contracts
- docs app build and routing
- scaffolder compilation

### 2.2 Unit tests — `artx-cli`

Use Rust unit tests for fast feedback on:

- config loading and path resolution
- command parsing and command behavior
- token parsing, resolving, and expression evaluation
- domain handlers and naming
- renderer output shape and alias handling
- manifest/storybook contract generation

Recommended crate coverage:

- `crates/cli/src/config.rs`
- `crates/cli/src/commands/*.rs`
- `crates/core/src/model/*`
- `crates/core/src/domain/*`
- `crates/parser/src/*`
- `crates/generator/src/*`
- `crates/renderer/*/src/*`

Minimum check when these areas change:

- targeted `cargo test` for the touched crate/module
- `cargo test --workspace` when the change affects shared behavior

### 2.3 Unit tests — `artx-create`

`artx-create` currently has no dedicated test harness, so this plan assumes we add one.

Test these behaviors:

- framework/package-manager detection
- prompt branching and defaults
- template selection
- scaffold file generation
- overwrite/skip behavior
- config template output
- package.json/bootstrap output

Recommended approach:

- add deterministic tests for pure functions
- add fixture-based tests for template output
- add integration tests that run scaffold logic in a temp directory

Minimum check when these areas change:

- `cd packages/artx-create && pnpm build`
- package-specific tests once added

### 2.4 Schema tests

Schema tests validate the configuration and token contracts themselves.

Test:

- JSON schema syntax validity
- required properties and allowed fields
- version constraints
- nested object strictness
- documented examples against the schema
- compatibility between schema wording and runtime behavior

For Artx this includes at least:

- `schemas/config.schema.json`
- `schemas/typography.schema.json`
- any future schema files for manifest, storybook, or example-specific contracts

Recommended checks:

- parse JSON schema files as JSON
- validate example configs against the schema contract
- keep schema descriptions aligned with runtime resolution rules

### 2.5 Config tests

Config tests verify that example configs and real-world configs resolve the way the docs claim.

Test:

- shared output root resolution via `settings.output`
- domain directories relative to the shared root
- explicit `output.paths` staying config-relative
- viewport order and alias resolution
- generate/parse/render flow with representative configs
- config version rejection for unsupported versions

Use fixture configs from:

- `examples/storybook`
- `packages/artx-website/artx.config.yaml`

### 2.6 Example tests

Examples are integration fixtures, not marketing samples.

Test:

- each example config parses
- each example builds successfully
- generated outputs land in the expected paths
- storybook example produces manifest-driven output

Examples to cover:

- `examples/storybook`
- `examples/storybook-colliers`

### 2.7 Docs app tests

The docs app must stay clean and navigable.

Test:

- docs build succeeds
- sidebar chapters and page slugs resolve
- short pages still carry the intended status metadata
- no blank pages or broken imports

Minimum check:

- `cd docs && pnpm build`

### 2.8 Prompt-folder docs checks

The `.prompt` folder is part of the project knowledge system.

Test:

- plan indexes link to the active plans
- onboarding/context remain in sync with architecture and config reality
- no empty or accidental placeholder markdown pages
- docs stay short where they are meant to be summaries

## 3. Change-to-test matrix

| Change type | Required checks |
|---|---|
| CLI core/runtime | targeted Rust tests + `cargo test --workspace` |
| Renderer changes | targeted renderer tests + full Rust workspace smoke |
| Config/schema changes | schema JSON validation + example config builds + docs build if docs changed |
| `artx-create` changes | `pnpm build` in `packages/artx-create` + tests once added |
| Example changes | example build path + root smoke checks |
| Docs-only changes | `cd docs && pnpm build` |
| Prompt-folder docs | verify links/structure manually and keep content concise |

## 4. Release gates

Before merging a meaningful change:

1. Run the smallest targeted tests first.
2. Run the relevant smoke check.
3. Run docs build when docs, config guidance, or schema wording changed.
4. Run example builds when shared output behavior changed.
5. Update this plan when the test surface changes.

## 5. Missing pieces to add

- a dedicated `artx-create` test suite
- schema example validation fixtures
- example build fixtures for the non-storybook apps
- contract tests for any future manifest/storybook schema changes

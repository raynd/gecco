# Engine migration: verification and handoff

This record applies to the first-stage layout. See the [technology migration
verification](technology-verification.md) for the current paths and checks.

The comparison point is `ad98381` (`v4.0.3`), not an earlier checkout that
contained Rust under `packages/`. The [migration matrix](migration-matrix.md)
accounts for every baseline crate and JS project, including intentionally
retired private APIs. The [tree](repository-structure.md),
[dependency graphs](dependency-architecture.md), [package ownership](package-ownership.md)
and [engine boundaries](engine-boundaries.md) describe the resulting sources.

## What ran locally

| Surface | Check and result |
|---|---|
| Rust | Locked Cargo metadata and workspace build, `cargo fmt --all --check`, and `cargo clippy --locked --workspace --all-targets` succeeded. Workspace tests: **410 passed, 0 failed, 0 ignored**. Clippy is not warning-free. |
| Architecture | Cargo metadata policy tests passed, including crate placement, the CLI composition-only rule, inner-layer policy and cross-engine dependency restrictions. The dependency-graph check reproduced **33 Cargo crates and 14 pnpm projects, with no internal npm edges**. No tracked Rust under `packages/`, obsolete engine-layer trees, or second addon implementation. |
| Workspace tooling | Frozen pnpm install, `pnpm lint` (including actionlint) and `pnpm build` succeeded. The root and three standalone Storybooks use pnpm 10.34.4. The independent research sandbox's frozen install also succeeded. No package was published. |
| TypeScript and documentation | Both TS distribution packages and both Starlight projects passed their TypeScript configurations. All eight presets' declarations typechecked. Both docs sites built (30 consumer pages, 28 developer pages), including workspace rustdoc. |
| Packages | Dry-run npm pack manifests for **11 distributable packages** contained their declared bin, main, types and export targets, including the scale token subpaths. All eight scale ESM entry points imported. All three Storybooks resolved the addon link to `packages/gecco-storybook-addons`. |
| Examples | DTCG and modular-scale token builds and validation succeeded. The Figma example was rebuilt and validated from the **committed snapshot**, using a temporary file-source config, not the live service. All three Storybooks typechecked and built. The sandbox token build/validation, typecheck, **28 tests**, and Vite preview build succeeded. Tracked Figma data was unchanged. |
| Component pipeline | CLI integration builds Button and Input values into catalog v1 and asserts resolved bindings and generated styles. The artifact test compiled one catalog into React, Handlebars and native HTML Buttons, checked byte-identical shared CSS, and typechecked the emitted TSX against React. Input is token data only. |
| Release tooling | **10 Node tests** passed across tag-layout discovery, publish outcomes, installer/archive behavior and component artifacts. `actionlint` accepted both workflows. The publish tests simulate registry responses; they are not a live publication. |
| Dependency audits | `pnpm audit` reported no known vulnerabilities. `cargo audit` exited successfully with unmaintained-dependency warnings for `chrono` and `unsafe-libyaml`. |

## CI and release changes

CI checks locked Cargo builds/tests, formatting and Clippy; checks the generated
dependency graph; and compiles the reference component artifacts. CI takes pnpm
from the root manifest. Release installs are frozen; tag replays without a
`packageManager` field keep a pnpm 10 fallback. Release discovers the Storybook
addon by its published name in the **tagged workspace**, so moving it does not
break replays of `v4.0.3`. Package names, registries, binary archive names and
the native target matrix were not changed.

## Not verified or intentionally outside the migration

- No live Figma fetch, hosted Actions run, Windows installer run, cross-platform
  release build, GitHub Release, registry publish or docs deployment was
  performed for this migration. Offline replay verifies processing, not remote
  credentials, service availability or platform-specific extraction.
- Catalog v1 is a CSS-oriented scalar projection, not lossless DTCG. Compound
  bindings and implicit viewport paths have [documented limits](../specifications/component-tokens.md).
  The scoped path behavior and the different standalone/configured generation
  formats were retained for compatibility, not silently redesigned.
- The [active backlog](../../.github/agent-context/active-task.md) records
  pre-existing scaffold-template mismatches, qualified renderer selection,
  handler failure policy and non-transactional writes. The eight packable
  presets still use repo-relative editor schema references. Nothing in this
  migration asserts a production-ready UI composition engine or agent API.

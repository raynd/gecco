# Technology-first migration: verification and compatibility

The original commands below describe the pre-isolation workspace. For current
command locations see [Getting started](../../README.md#getting-started).

## Workspace-root isolation checks

The split was also exercised in a disposable local clone with the working
source and no existing `node_modules/` or Cargo target directory:

- `cargo test --manifest-path rust/Cargo.toml --locked --offline --workspace`:
  410 passed. Workspace Clippy completed with warnings; the release CLI built.
- `pnpm --dir nodejs install --frozen-lockfile` and separate frozen installs in
  the three Storybooks and sandbox succeeded. `pnpm --dir nodejs lint` and the
  dependency graph check passed. A mixed commit in the clone ran the real
  hooks, formatting staged files in `scripts/`, `schemas/` and a Node package;
  an invalid commit message was rejected and pre-push lint passed.
- `pnpm --dir nodejs build`, CLI `init --template minimal` and
  `node --test scripts/test-component-artifacts.mjs` exercised the relocated
  templates, catalog producer, all three Button targets and generated TSX.
  The three Storybooks typechecked and built, the sandbox passed 28 tests and
  built, and the two docs builds produced 30 and 28 pages, including rustdoc.
  The Figma run used the committed files via a file-source config in the
  clone, never the live API.
- `node --test scripts/test-cli-archive.cjs scripts/test-release-workflow.mjs`:
  10 passed, including tagged workspace discovery and archive installation.
  `actionlint` accepted both workflows. No hosted job, deployment or
  publication was performed.

The comparison point is `v4.0.3` (`ad98381`). The [repository tree](repository-structure.md),
[two-stage inventory](technology-migration.md), [dependency graphs](dependency-architecture.md)
and [engine boundaries](engine-boundaries.md) describe the source, not build output.
The [first-stage verification](migration-verification.md) is a separate historical run.

## What ran

Local platform: macOS arm64, Rust/Cargo 1.93.1, Node 24.21.0. The root and three
Storybooks used pnpm 10.34.4; the unpinned standalone sandbox's frozen install
used pnpm 11.25.0. Commands below are from the repository root unless noted.

| Surface | Commands | Observed outcome |
|---|---|---|
| Workspace and engine assembly | `cargo metadata --locked --format-version 1 --no-deps`; `cargo build --locked --workspace`; `cargo build --locked -p composition-tokens`; `cargo build --locked -p composition-components` | 33 member crates under `rust/`; default output at `target/`. Each composition crate builds without the CLI or the other engine. |
| Rust behavior and boundaries | `cargo test --locked --workspace`; `cargo test --locked -p application-tokens --test architecture`; `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets` | **410 passed, 0 failed, 0 ignored**, including the four dependency-policy tests. Formatting passed. Clippy completed with warnings, not a warning-free build. CLI integration covered init, build, validation, conversion, generation, cleanup, and component compilation. |
| Native executable and public schemas | `cargo build --locked --release -p gecco-cli`; `target/release/gecco --version`; `target/release/gecco <command> --help` for all seven commands; `cargo run --locked -q -p domain-components --example export_component_spec_schema`; `git diff --exit-code HEAD -- contracts/component-spec/v1.schema.json schemas` | Release binary reported `gecco 4.0.3`. Help resolved for every command. Regenerated component schema was byte-identical; public input and manifest schemas unchanged. |
| Workspace installs and graph | `pnpm install --frozen-lockfile --ignore-scripts` at root and from each standalone directory; `node scripts/dependency-architecture.mjs --check` | All five lockfiles resolved. The graph reproduced 14 root workspace projects including root, with no internal npm dependency declarations. All three standalone Storybook links resolved to the same addon directory. |
| Packages and lint | `pnpm build`; `pnpm lint`; `pnpm exec tsc --noEmit -p <project>/tsconfig.json` for both docs apps, scaffolder and addon; `pnpm exec tsc --noEmit --strict --skipLibCheck --module nodenext --moduleResolution nodenext typescript/packages/gecco-typography/scales/*/index.d.ts` | CLI, scaffolder and addon built; all four project configs and eight declarations typechecked. Biome and actionlint passed. The typography packages ship JS, declarations and data as source; there is no compilation step. |
| Documentation | `pnpm --filter @raynd/gecco-docs-consumer build`; `pnpm --filter @raynd/gecco-docs-developer build` | Built **30 consumer pages and 28 developer pages**. Developer build ran workspace rustdoc and included `dist/rustdoc/domain_tokens/index.html` and `dist/rustdoc/application_components/index.html`. Neither static site was deployed. |
| Standalone consumers | `gecco build` and `gecco validate` with the relocated release binary in the DTCG example, modular-scale example and sandbox; `sh scripts/typecheck-examples.sh`; `pnpm build-storybook` in each Storybook; `pnpm --dir typescript/apps/components-sandbox test` and `build` | All four projects typechecked, all three static Storybooks built, and the sandbox passed **28 tests** and built with Vite. Figma-specific verification is described below. |
| Catalog, filesystem delivery and release tooling | `node --test scripts/test-release-workflow.mjs scripts/test-cli-archive.cjs scripts/test-component-artifacts.mjs` | **11 passed**. A real token build emitted catalog v1; the component CLI read it and delivered React, Handlebars and native HTML Buttons through the filesystem adapter. The test compared CSS across targets and typechecked the generated TSX. Release tests exercised moved manifest version bumps, old/new tagged addon paths, archive replacement and registry responses without publishing. |
| Source hygiene | `git ls-files`; `git diff --check HEAD`; `git diff --exit-code HEAD -- examples/storybook-figma/src/tokens`; `cargo audit --no-fetch` | All 33 member manifests and all 18 JS manifests have migration destinations. No tracked dependency trees, Cargo/build outputs, built sites, logs or caches. All 16 tracked Figma snapshot files unchanged. Cached Rust advisories reported existing maintenance warnings for `chrono` and `unsafe-libyaml`. |

**Figma verification was offline.** The committed colors/viewports files and
spacing/typography resolvers were processed using `gecco build` and `gecco validate`
in a temporary file-source project. Its generated artifacts supplied the Figma
Storybook build. This tests the committed snapshot and downstream consumption,
not Figma authentication or a live fetch. Do not run `gecco build` in the
unmodified Figma example as a substitute: it materializes tracked sources.

## Directional adapter layout follow-up

After the 23 crate moves, `cargo metadata --locked --offline --no-deps
--format-version 1` matched the pre-move package names, versions, features,
target identities and dependency declarations across all 33 crates (ignoring
relocated paths). The workspace tests again passed **410/410**, including the
crate-location and dependency checks. Formatting, Clippy (with warnings) and
the release CLI build completed. `node --test scripts/test-component-artifacts.mjs`
exercised the catalog handoff, three Button targets and generated TSX;
`node scripts/dependency-architecture.mjs --check` found no graph drift.
`pnpm --filter @raynd/gecco-docs-consumer --filter @raynd/gecco-docs-developer lint`
and the same filters with `run build` passed, including workspace rustdoc.
These follow-up checks did not contact Figma, publish packages or deploy either site.

## Distribution and release compatibility

- Compared the 18 current package manifests to their baseline counterparts by
  package name. Versions, public exports, binaries, file lists, registries,
  platform declarations and dependency contracts were retained; the standalone
  addon `link:` paths and npm `repository.directory` metadata follow the move.
- Ran `npm pack --json --ignore-scripts --pack-destination <temp>` in each of
  the **11 distributions**. Checked the archive contents against declared
  exports, `main`, `types` and `bin`. Imported each of the eight packed scale
  modules and its `./scale.json` from a temporary consumer. All eight editor
  schema references also resolve **inside the checkout**.
- Installed the three `@raynd` tarballs in a temporary external project with
  `npm install --foreground-scripts --ignore-scripts=false --no-audit --no-fund`.
  The launcher's real postinstall consumed the locally built release archive
  through a simulated GitHub response. The installed `gecco --version` and
  `gecco-create --version` returned 4.0.3; `gecco-create --help` ran and the
  addon root export resolved. The Storybook builds exercised the addon in its
  intended bundler environment. A separate `pnpm add --offline` attempt lacked
  registry metadata for `tar`; a normal `pnpm add` succeeded. No private release
  asset was requested.
- The CLI command names, config format, generated artifact formats, binary
  archive names and five release targets were retained. **Source-checkout
  paths changed**: use root `target/release/gecco`, not the npm wrapper's old
  build directory. Release packaging sets `CARGO_TARGET_DIR` explicitly.
  Publish jobs locate each package by name in the **tagged** workspace. The
  release driver's synchronized-branch preflight now reads both divergence
  counts; the old command returned one count but required two.

## Removals, retained inputs and limits

The technology move removed the `.cargo/config.toml` target-dir override and
merged the research index into the standalone sandbox README. It did not
retire any of the 33 input crates or 11 distributions. In the preceding
engine migration, the unconsumed preset crate was consolidated into domain
scale rules and the active scale adapter; duplicate parser traversal,
unused private ports and obsolete CLI wiring were removed. [ADR 0010](../decisions/0010-engine-assembly.md)
lists these private API changes and replacements. Versioned schemas, template
assets, independent lockfiles and materialized Figma tokens were retained.

No hosted CI, live Figma request, cross-platform release build, Windows
installer execution, registry publication, GitHub Release or deployment was
performed. The catalog is a scalar projection, not lossless DTCG; Button is
the reference component, not a page composer. Packed typography editor
schema links still require a mapping outside the checkout. Previously
recorded [scaffold-template limitations](../../.github/agent-context/active-task.md)
remain; the install smoke test is not a claim that every template produces a
valid full project.

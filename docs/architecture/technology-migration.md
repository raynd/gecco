# Technology-first migration matrix

The destination column includes the workspace-root isolation described in
[ADR 0012](../decisions/0012-toolchain-workspaces.md).

Input: the staged, working engine migration on top of `ad98381` (`v4.0.3`), not the older release tree. Inventory taken from Cargo metadata and Git before the technology move. The [first-stage ledger](migration-matrix.md) maps the release to this input. Paths below are repository-relative.

The inventory contains **33 Rust member manifests and 18 `package.json` files**:
14 root pnpm projects including root, three independent Storybooks, and one
independent Vite sandbox. Eleven projects are npm distributions, not eighteen.
The [verification record](technology-verification.md) gives the commands and limits.
The destination column includes the final [directional port and adapter directories](../decisions/0011-port-and-adapter-directions.md); Cargo names did not change.
Immediately before this last step the 21 `adapter-*` and two `port-*` packages
lived at `rust/engines/<engine>/crates/<package-name>/`. Only these 23 crate
directories moved in that step; no crate was split, merged or retired.

| Existing location | New location | Responsibility | Action | Verification |
|---|---|---|---|---|
| `apps/gecco-cli` | `rust/apps/gecco-cli` | Native command driver, configuration, reporting and init | move | `cargo test -p gecco-cli` via workspace suite; CLI/artifact parity |
| `contracts/artifact-ports` | `rust/contracts/artifact-ports` | Shared file delivery, removal and probe traits | move | `cargo test -p port-artifacts` via workspace suite; CLI/artifact parity |
| `contracts/token-catalog` | `rust/contracts/token-catalog` | Versioned catalog wire types and scoped lookup | move | `cargo test -p token-catalog` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-render-colors` | `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-colors` | Renderer: colors | move | `cargo test -p adapter-render-colors` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-render-css` | `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-css` | Renderer: css | move | `cargo test -p adapter-render-css` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-render-dtcg` | `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-dtcg` | DTCG materialization via `DtcgWriter` | move | `cargo test -p adapter-render-dtcg` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-render-js` | `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-js` | Renderer: js | move | `cargo test -p adapter-render-js` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-render-json` | `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-json` | Renderer: json | move | `cargo test -p adapter-render-json` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-render-layout-stage` | `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-layout-stage` | Renderer: layout-stage | move | `cargo test -p adapter-render-layout-stage` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-render-manifest` | `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-manifest` | Renderer: manifest | move | `cargo test -p adapter-render-manifest` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-render-scss` | `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-scss` | Renderer: scss | move | `cargo test -p adapter-render-scss` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-render-spacing` | `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-spacing` | Renderer: spacing | move | `cargo test -p adapter-render-spacing` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-render-storybook` | `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-storybook` | Renderer: storybook | move | `cargo test -p adapter-render-storybook` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-render-token-catalog` | `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-token-catalog` | Renderer: token-catalog | move | `cargo test -p adapter-render-token-catalog` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-render-typography` | `rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-typography` | Renderer: typography | move | `cargo test -p adapter-render-typography` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-tokens-figma` | `rust/engines/design-token-engine/crates/adapters/outbound/sources/tokens-figma` | Figma retrieval and normalization | move | `cargo test -p adapter-tokens-figma` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-tokens-file` | `rust/engines/design-token-engine/crates/adapters/outbound/sources/tokens-file` | File/resolver retrieval and typed DTCG parsing | move | `cargo test -p adapter-tokens-file` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/adapter-tokens-scale` | `rust/engines/design-token-engine/crates/adapters/outbound/sources/tokens-scale` | Configured modular scale source generation and delivery | move | `cargo test -p adapter-tokens-scale` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/application-tokens` | `rust/engines/design-token-engine/crates/application-tokens` | Token build, validation, conversion, generation and cleanup use cases | move | `cargo test -p application-tokens` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/composition-tokens` | `rust/engines/design-token-engine/crates/composition-tokens` | Configured token engine assembly | move | `cargo test -p composition-tokens` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/domain-tokens` | `rust/engines/design-token-engine/crates/domain-tokens` | Token model, resolution, viewport and scale rules | move | `cargo test -p domain-tokens` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/port-outbound` | `rust/engines/design-token-engine/crates/ports/outbound/token-output` | Token rendering and DTCG materialization ports | move | `cargo test -p port-outbound` via workspace suite; CLI/artifact parity |
| `engines/design-token-engine/crates/port-token-parser` | `rust/engines/design-token-engine/crates/ports/outbound/token-parser` | Driven DTCG payload parser contract | move | `cargo test -p port-token-parser` via workspace suite; CLI/artifact parity |
| `engines/ui-component-generator/crates/adapter-components-json` | `rust/engines/ui-component-generator/crates/adapters/outbound/sources/components-json` | Read and validate the JSON component specification | move | `cargo test -p adapter-components-json` via workspace suite; CLI/artifact parity |
| `engines/ui-component-generator/crates/adapter-render-component-css` | `rust/engines/ui-component-generator/crates/adapters/outbound/outputs/render-component-css` | Renderer: component-css | move | `cargo test -p adapter-render-component-css` via workspace suite; CLI/artifact parity |
| `engines/ui-component-generator/crates/adapter-render-hbs` | `rust/engines/ui-component-generator/crates/adapters/outbound/outputs/render-hbs` | Renderer: hbs | move | `cargo test -p adapter-render-hbs` via workspace suite; CLI/artifact parity |
| `engines/ui-component-generator/crates/adapter-render-native-html` | `rust/engines/ui-component-generator/crates/adapters/outbound/outputs/render-native-html` | Renderer: native-html | move | `cargo test -p adapter-render-native-html` via workspace suite; CLI/artifact parity |
| `engines/ui-component-generator/crates/adapter-render-react` | `rust/engines/ui-component-generator/crates/adapters/outbound/outputs/render-react` | Renderer: react | move | `cargo test -p adapter-render-react` via workspace suite; CLI/artifact parity |
| `engines/ui-component-generator/crates/adapter-token-catalog-source` | `rust/engines/ui-component-generator/crates/adapters/outbound/sources/token-catalog-source` | Read, validate and merge produced catalogs | move | `cargo test -p adapter-token-catalog-source` via workspace suite; CLI/artifact parity |
| `engines/ui-component-generator/crates/application-components` | `rust/engines/ui-component-generator/crates/application-components` | Catalog-backed component compilation and ports | move | `cargo test -p application-components` via workspace suite; CLI/artifact parity |
| `engines/ui-component-generator/crates/composition-components` | `rust/engines/ui-component-generator/crates/composition-components` | Component renderer/source/sink assembly | move | `cargo test -p composition-components` via workspace suite; CLI/artifact parity |
| `engines/ui-component-generator/crates/domain-components` | `rust/engines/ui-component-generator/crates/domain-components` | Component specification, validation and IR | move | `cargo test -p domain-components` via workspace suite; CLI/artifact parity |
| `infrastructure/filesystem-artifacts` | `rust/infrastructure/filesystem-artifacts` | Filesystem implementation of the artifact port | move | `cargo test -p adapter-sink-fs` via workspace suite; CLI/artifact parity |
| `docs/consumer` | `nodejs/apps/docs-consumer` | @raynd/gecco-docs-consumer: Independent documentation application | move | Frozen install and build/typecheck or package export inspection |
| `docs/developer` | `nodejs/apps/docs-developer` | @raynd/gecco-docs-developer: Independent documentation application | move | Frozen install and build/typecheck or package export inspection |
| `examples/storybook-dtcg` | `examples/storybook-dtcg` | storybook-dtcg: Standalone example/prototype | retain | Frozen install and build/typecheck or package export inspection |
| `examples/storybook-figma` | `examples/storybook-figma` | storybook-figma: Standalone example/prototype | retain | Frozen install and build/typecheck or package export inspection |
| `examples/storybook-modular-scale` | `examples/storybook-modular-scale` | gecco-storybook-modular-scale: Standalone example/prototype | retain | Frozen install and build/typecheck or package export inspection |
| `.` | `nodejs/` | gecco: Private workspace tooling | retain | Frozen install and build/typecheck or package export inspection |
| `packages/gecco-create` | `nodejs/packages/gecco-create` | @raynd/gecco-create: npm scaffolder and templates | move | Frozen install and build/typecheck or package export inspection |
| `packages/gecco-engine` | `nodejs/packages/gecco-engine` | @raynd/gecco-engine: npm CLI launcher/installer | move | Frozen install and build/typecheck or package export inspection |
| `packages/gecco-storybook-addons` | `nodejs/packages/gecco-storybook-addons` | @raynd/gecco-storybook-addons: Published Storybook specimens | move | Frozen install and build/typecheck or package export inspection |
| `packages/gecco-typography/scales/augmented-fourth` | `nodejs/packages/gecco-typography/scales/augmented-fourth` | @gecco/typography-scale-augmented-fourth: Independent JS/types/DTCG preset | move | Frozen install and build/typecheck or package export inspection |
| `packages/gecco-typography/scales/golden-ratio` | `nodejs/packages/gecco-typography/scales/golden-ratio` | @gecco/typography-scale-golden-ratio: Independent JS/types/DTCG preset | move | Frozen install and build/typecheck or package export inspection |
| `packages/gecco-typography/scales/major-second` | `nodejs/packages/gecco-typography/scales/major-second` | @gecco/typography-scale-major-second: Independent JS/types/DTCG preset | move | Frozen install and build/typecheck or package export inspection |
| `packages/gecco-typography/scales/major-third` | `nodejs/packages/gecco-typography/scales/major-third` | @gecco/typography-scale-major-third: Independent JS/types/DTCG preset | move | Frozen install and build/typecheck or package export inspection |
| `packages/gecco-typography/scales/minor-second` | `nodejs/packages/gecco-typography/scales/minor-second` | @gecco/typography-scale-minor-second: Independent JS/types/DTCG preset | move | Frozen install and build/typecheck or package export inspection |
| `packages/gecco-typography/scales/minor-third` | `nodejs/packages/gecco-typography/scales/minor-third` | @gecco/typography-scale-minor-third: Independent JS/types/DTCG preset | move | Frozen install and build/typecheck or package export inspection |
| `packages/gecco-typography/scales/perfect-fifth` | `nodejs/packages/gecco-typography/scales/perfect-fifth` | @gecco/typography-scale-perfect-fifth: Independent JS/types/DTCG preset | move | Frozen install and build/typecheck or package export inspection |
| `packages/gecco-typography/scales/perfect-fourth` | `nodejs/packages/gecco-typography/scales/perfect-fourth` | @gecco/typography-scale-perfect-fourth: Independent JS/types/DTCG preset | move | Frozen install and build/typecheck or package export inspection |
| `research-discovery/components-sandbox` | `nodejs/apps/components-sandbox` | components-sandbox: Standalone example/prototype | move | Frozen install and build/typecheck or package export inspection |
| `contracts/component-spec/v1.schema.json` | `contracts/component-spec/v1.schema.json` | Generated, language-neutral component spec schema | retain | Schema parity, artifact/installer tests, workflow lint or build |
| `schemas/config.schema.json` | `schemas/config.schema.json` | Public editor or manifest schema | retain | Schema parity, artifact/installer tests, workflow lint or build |
| `schemas/manifest.schema.json` | `schemas/manifest.schema.json` | Public editor or manifest schema | retain | Schema parity, artifact/installer tests, workflow lint or build |
| `schemas/scales.schema.json` | `schemas/scales.schema.json` | Public editor or manifest schema | retain | Schema parity, artifact/installer tests, workflow lint or build |
| `schemas/typography.schema.json` | `schemas/typography.schema.json` | Public editor or manifest schema | retain | Schema parity, artifact/installer tests, workflow lint or build |
| `schemas/viewports.schema.json` | `schemas/viewports.schema.json` | Public editor or manifest schema | retain | Schema parity, artifact/installer tests, workflow lint or build |
| `scripts/dependency-architecture.mjs` | `scripts/dependency-architecture.mjs` | Repository automation: dependency-architecture | retain | Schema parity, artifact/installer tests, workflow lint or build |
| `scripts/lint-workflows.sh` | `scripts/lint-workflows.sh` | Repository automation: lint-workflows | retain | Schema parity, artifact/installer tests, workflow lint or build |
| `scripts/release.mjs` | `scripts/release.mjs` | Repository automation: release | retain | Schema parity, artifact/installer tests, workflow lint or build |
| `scripts/test-cli-archive.cjs` | `scripts/test-cli-archive.cjs` | Repository automation: test-cli-archive | retain | Schema parity, artifact/installer tests, workflow lint or build |
| `scripts/test-component-artifacts.mjs` | `scripts/test-component-artifacts.mjs` | Repository automation: test-component-artifacts | retain | Schema parity, artifact/installer tests, workflow lint or build |
| `scripts/test-release-workflow.mjs` | `scripts/test-release-workflow.mjs` | Repository automation: test-release-workflow | retain | Schema parity, artifact/installer tests, workflow lint or build |
| `scripts/typecheck-examples.sh` | `scripts/typecheck-examples.sh` | Repository automation: typecheck-examples | retain | Schema parity, artifact/installer tests, workflow lint or build |
| `engines/design-token-engine/examples/component-tokens` | `rust/engines/design-token-engine/examples/component-tokens` | Canonical Button/Input token example | move | End-to-end builds, architecture checks and release tests |
| `engines/ui-component-generator/examples/button` | `rust/engines/ui-component-generator/examples/button` | Reference Button specification | move | End-to-end builds, architecture checks and release tests |
| `research-discovery/README.md` | `nodejs/apps/components-sandbox/README.md` | Prototype guidance | merge into the only prototype's README | Sandbox typecheck, tests and build |
| `.github/workflows/ci.yml` | `.github/workflows/ci.yml` | CI checks | retain | End-to-end builds, architecture checks and release tests |
| `.github/workflows/release.yml` | `.github/workflows/release.yml` | Tagged native archives and npm distribution | retain | End-to-end builds, architecture checks and release tests |
| `.husky/pre-commit` | `scripts/git-hooks/pre-commit` | Developer pre-commit driver | retain | End-to-end builds, architecture checks and release tests |
| `Cargo.toml`, `Cargo.lock` | `rust/` | One Rust workspace and lockfile | rebase member paths; preserve dependency resolution | `cargo metadata --locked`, workspace build/test |
| `pnpm-workspace.yaml`, `pnpm-lock.yaml` | `nodejs/` | Node workspace and lockfile | rebase member/importer paths | `pnpm install --frozen-lockfile` |
| Standalone `pnpm-workspace.yaml` and `pnpm-lock.yaml` files | alongside each of the four consumers above | Independent dependency versions and install lifecycle | keep local workspaces; rebase Storybook addon links | four separate frozen installs and builds |
| `.github/agent-context/`, `.github/skills/`, `.notes/`, public READMEs | same owners or with their moved project | Contributor guidance, design history and usage | update current source maps; distinguish historical layouts | relative links, Starlight builds |
| `.cargo/config.toml` | `rust/target/` (Cargo default) | Former target-dir override | remove | Cargo metadata, release build, rustdoc link and native archive checks |

The addon is the distribution and integration; Figma is an engine adapter. A
second `integrations/` tree would not own code. The sandbox is a private
application, not compiler output. There is no umbrella typography package:
the eight leaf packages ship ready-to-import JS, declarations and DTCG files.
The versioned component schema belongs in `contracts/`; the manifest schema
stays at its existing public `schemas/` path. No speculative UI specification,
agent app or page-composition engine is introduced. See the [resulting tree](repository-structure.md).

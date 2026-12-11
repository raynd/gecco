# Active Task & Roadmap

> **Status:** All five token commands use application orchestration under ADRs
> 0002-0005. The component compiler now has its own application workflow and a
> versioned token-catalog handoff; it remains experimental.
> Latest workspace tests passed, including the architecture-policy checks and
> the component catalog CLI integration test. Consumer/developer documentation
> and generated rustdoc builds pass.
> All example token builds/validation pass offline (Figma through its committed
> snapshot), as does sandbox token build/validation. Workspace Clippy completes
> with existing warnings; strict workspace Clippy remains blocked by them.
> Root/package/example/research/workflow lint passes, including the renamed
> pipeline SVG with its accessible title. Migrated YAML/JSON viewport scaffolds
> build and validate, with permanent regressions. Full scaffold smoke checks
> expose unchanged typography-template failures: YAML dimension objects are
> rejected, and JSON mixed font/typography roots fail validation. Rust CLI init
> also leaves Handlebars output-path sections unresolved. These pre-existing
> template issues are not repaired by the rename. No live Figma build was run.
> Strict Clippy remains blocked by pre-existing warnings. The latest completed
> release before the physical workspace migration was `v4.0.2` (`ef16983`).
> ADR 0009 documents the engine-owned layout and shared contracts.
> No live Figma build was run.
> `examples/storybook-figma` requires `FIGMA_PAT`; file-based examples and
> local mock/in-process fixtures work offline. Detailed history lives in git
> log / commit messages; this file tracks current state only.

## Current architecture refactor

The component compiler orchestration has moved from the CLI into
`application-components::compile_project`. Component-specific ports are owned
by that application; shared artifact delivery contracts live in
`port-artifacts`. The independent compiler handoff is the versioned
`token-catalog` contract emitted with `gecco build --format catalog` and read
by `--token-catalog` (with `--tokens` retained as an alias). The old
token-resolver-registry adapter is removed. Workspace tests and architecture
policy checks pass for this boundary change, including the end-to-end catalog
handoff test. Related documentation is updated. This remains an experimental
component pipeline, not a production support claim. Target renderers reject
unsafe component markup names and escape literal attribute/text values;
Handlebars and native HTML placeholders use escaped double braces. Catalog values are
CSS-oriented string projections, not a lossless DTCG export; composite-token
formatting remains limited.

The security review's reported issues are addressed: the engine package now
uses `tar` 8.1.7 and extracts only the root regular `gecco` archive entry;
component targets reject unsafe structural names and escape generated markup,
and dynamic Handlebars/native HTML values use escaped interpolation. The Rust
workspace tests and both docs builds pass. The workspace-wide `pnpm audit` is
clean; `cargo audit` reports only unmaintained-crate warnings.

The component contract/security follow-up publishes
`gecco/component-spec/1` as a generated JSON Schema with strict recursive
validation, including untagged object variants. The shared component CSS
renderer escapes selector data and rejects declaration-boundary characters
with explicit errors. Astro/Starlight/sharp and Mermaid/KaTeX dependencies
were updated, and a `css-what` patched-version override clears `pnpm audit`.
Cargo advisory updates remove vulnerable crate versions; `cargo audit` now
reports only the unmaintained `chrono` and `unsafe-libyaml` warnings. The
user-provided untracked `Prompt.md` remains untouched.

## Roadmap

### ✅ Complete (summary)

Engine-owned crate layout with the `<layer>-<role>-<subject>` naming
and port-driven build/validate/generate/convert/clean token use cases;
the tokens domain with its full adapter set (component crates now live under
`engines/ui-component-generator/adapters/outbound/`; see the component
compiler PoC entry above for their current state); the
Figma → DTCG normalization (real API only, on-disk materialization, unified
viewport resolution shared with the `file` source); the
`docs-consumer`/`docs-developer` split; the shared
`@raynd/gecco-storybook-addons` package (specimens + grid/text-box-fit
controls) consumed by all three Storybook examples; one shared, per-package
Biome policy; and this `.github/agent-context`/`.notes` restructure (short AI jump-in vs.
longer human strategy, plus `skills.md`). Full dated history:
`git log --oneline`.

### 🔄 Active

**Component compiler PoC in `packages/gecco-engine` (renamed from `gecco-cli**;
npm package `@raynd/gecco-engine`, binary stays `gecco`): the Rust workspace now
compiles the canonical Button specification end to end. `application-components`expands both base- and state-context`Dispatch`bindings per declared enum value
(e.g. the hover fill depends on`variant`); the IR records `dispatch`+`dispatch_value`per resolved rule and dedupes on (context, property, dispatch
value). The shared`adapter-render-component-css` adapter emits the companion CSS
grouped by dispatch value (`:where([data-<prop>="<value>"])`, zero specificity)
with the cascade base < variant < states (state declaration order in the
interaction contract is ascending priority — `Interaction::state_names()`is now
declaration order).`render-react`, `render-hbs`and`render-native-html`implement the`ComponentRenderer`port and delegate CSS to the shared adapter.
The native HTML target emits a plain`<button>`fragment with`data-gecco` scope,
prop-bound placeholders (`{{prop}}`), dispatch/state/event attributes, and
slots rendered inside the root element (after opening tag + attrs). Engine
workspace: all test suites pass, 0 failures; both e2e runs exit 0 (54 tokens
resolved, 0 unresolved). All six known output defects are fixed and verified:
`adapter-render-component-css::declaration()`owns the declaration-terminating
semicolon (exactly one per declaration); the token-catalog renderer formats
Duration/Transition values (no literal`"transition"`); the React renderer wraps its body in `return (…)`, maps JSX
attribute names (`class`→`className`, `for`→`htmlFor`, `tabindex`→`tabIndex`,
`readonly`→`readOnly`) and feeds a slot from an explicit optional `SlotRef.prop`binding (falling back to the camelCase slot name) — button.json now binds`content`→`label`, and validation rejects slot bindings to undeclared
properties. Handlebars helpers are pushed as plain literals (the `format!`brace-escape hazard is gone): dispatch attributes use escaped double stashes`{{prop}}`, state flags render as conditional attributes `{{#if prop}}
attr=""{{/if}}`, and the `data-gecco`marker uses the styling scope, matching
React, native HTML and the shared CSS. **One newly discovered open defect (investigated,
not yet implemented):**`tokens-file`'s parsers (`json_parser.rs::
convert_token_value`and its yaml twin) fall back to`serde_yaml`string serialization for complex token types (fontWeight, duration,
transition, shadow, border, gradient, cubicBezier, strokeStyle), producing
trailing-newline / multi-line string values that leak into generated CSS (e.g.`font-weight: 500\n;`). Pre-existing — the file is byte-identical to the
committed gecco-cli copy. Safe to fix in place: `token_value_to_css`is the
only TokenValue→CSS consumer in the engine, and the domain value types live in`engines/design-token-engine/domain/src/ast/token.rs`; fix = typed parse arms for
FontWeight (number→Number, string→Named), Duration (`"120ms"`or`{value, unit}`) and Transition (`{duration, easing?, delay?}`→
TransitionValue) in both parsers, plus trimming the fallback's trailing
newline. Session state: nothing committed;`packages/gecco-engine/`remains untracked
whole (the migration move) with regenerable e2e output under its`dist/`.

**Gecco naming migration:** Generative Component Compiler, inspired by the
adaptable gecko. CLI/package/configuration/skill names, docs and release tooling
use the new identity. Private Rust crates and imports use role-based names
without a product prefix; domain/application errors do not name a CLI config.
Manifests use `generatorVersion`, token metadata uses `$extensions.ds`, viewport
globals use `currentViewport*`, and Button CSS uses `--button-*` with the
`tokens` and `components` layers. These names stay stable across future product
renames; no naming configuration or compatibility alias layer was added.
Storybook specimens, story descriptions and generated stories are product-neutral:
no compiler-name/version badges or branded footers; dates remain visible and
generator versions stay in manifest metadata. Toolbar IDs use `specimens/*`.
GitHub access as `raynd` and `origin` at `git@github.com:raynd/gecco.git` are
verified. Figma snapshots are preserved apart from namespace substitutions.
Storybook CI now generates manifests before typechecking, matching local
verification; the previous published commit's CI failed on missing manifests.
Renamed packages and binary assets require a subsequent publication/release.

**Component specification experiment:** the project skill
[`gecco-ui-architecture`](../skills/gecco-ui-architecture/SKILL.md) guides the next
single-Button experiment: CEM-aligned public metadata, DTCG composite token
bindings, a framework-neutral Rust model, decoupled functionality/markup/styling,
layered CSS and constrained AI-readable contracts. The skill's next step —
a working component pipeline — was then implemented (see the component
compiler PoC entry above); the hand-authored Button sandbox remains prior art,
not generated output.

**Viewport contract simplification complete (ADR 0006):** `domains.viewports` and static
`viewport.<name>` dimension tokens replace the breakpoint domain, optional YAML
axis, aliases, mode maps and fallback thresholds. The token domain validates
lowercase identifiers, distinct finite non-negative px widths and one `0px`
base. Application build/validation load the contract first; validation does not
materialize it. Unknown responsive references fail. Examples and scaffolding
are migrated; viewport presets remain future work. Nested static color groups
are no longer mistaken for responsive paths; explicit color scopes remain
validated. The user reports a successful live Figma build with the
`Viewports` / `viewport/*` contract; no agent live fetch was performed.
Outbound crates are restored as siblings of inbound adapters.

**Viewport Storybook stories complete:** all three examples expose
`Foundation/Viewports/Contract` through the shared `ViewportSpecimen`.
Names, widths and order come directly from each viewport manifest. The table
shows inclusive minima, exclusive next boundaries, the unbounded last range
and CSS activation; active rows and iframe dimensions reuse the existing
provider. Addon/example lint, addon build, all three typechecks and Storybook
builds, and the consumer docs build pass. Chromium checks verified manifest
rows, exact/before-threshold switching, live dimensions and narrow-layout
containment in all three examples. Temporary static servers were stopped.

**Hexagonal architecture refactor — token command boundaries complete:** the
[runtime overview](../../docs-developer/src/content/docs/architecture/overview.mdx)
maps the application build orchestration, configured source loaders, token handlers,
renderer dispatch and output writes.
[ADR 0002](../../docs-developer/src/content/docs/decisions/0002-token-application-boundary.mdx)
defines use-case ownership and the staged migration. The application preparation
API accepts domain data and an injected handler; it returns resolved and
processed tokens plus typed warnings. It imports neither the CLI nor adapters.
`TokenLoader` now hides configured retrieval; file/Figma adapters implement it,
and `MaterializedTokenLoader` composes an upstream loader and a `DtcgWriter`.
The container owns source selection; the old build `source.rs` is removed.
ADR 0003 records this composition and the distinct validation semantics.
ADR 0004 moves project ordering, contract/viewport policy and artifact delivery
into `build::build_project`. CLI generation moved to the scale adapter; the
former application viewport-axis module is removed by ADR 0006. `TokenGenerator` remains a
pre-step before token ingestion; `RendererRegistry` exposes format lookup
without the container. Viewport-contract loading now uses `TokenLoader` directly.
In-memory tests cover ordering, contract reuse, metadata, diagnostics, preview
and partial failures. Cargo metadata tests enforce normal/build dependencies,
including optional/target edges, while permitting dev-only contract tests.
`build_integration.rs` guards exact
CSS, selected-format stdout/file equivalence, override-before-alias behavior,
manifest/schema output, failure boundaries and responsive inheritance.
`output_parity.rs` uses Cargo's test binary and no longer contains
phase-completion placeholders; its example smoke checks are distinguished
from real structural parity. No live Figma build is part of this phase.

ADR 0005 extracts `validate_project`, `convert_tokens`, `generate_tokens` and
`clean_project`. `composition/commands.rs` composes their dependencies.
`ValidationSource` preserves preflight ordering and non-materializing selected
Figma retrieval; `TokenSerializer` preserves conversion's registry shape and the
standalone four-step demo's nested shape. `ArtifactRemover` and `DirectoryProbe`
keep deletion and non-destructive writability probing in the filesystem adapter.
The obsolete CLI renderer factory is removed. Architecture guards cover all five
token command modules; offline/in-memory cases cover command-specific failures,
output shapes, probe preservation and cleanup sidecars.

**Remaining scope:** intentional behavior changes and new component features,
not token-command orchestration. Initialization remains outer template scaffolding.
Do not introduce build materialization into validation's selected-domain Figma path.
Handler fail-open behavior, qualified renderer selection, dry-run source writes
and non-transactional output are known gaps, not silently approved contracts.
Agent guidance now lives in `.github/copilot-instructions.md`,
`.github/agent-context/` and `.github/skills/`.

**Button component suite** in `research-discovery/components-sandbox`:
token CSS (`--button-*`), `@layer components` + `@scope` styles,
framework-agnostic state machine, `renderButtonText` / `renderButtonIcon` /
`renderButtonWithIcon`, Vite preview. Lint, typecheck, Vitest, Vite build and a
Chromium visual/interaction check pass. Open: component values are provisional
(Figma Button collections not ingested — needs a valid `FIGMA_PAT`); the CSS
projection in `engines/design-token-engine/domain/src/ast/render.rs` treats the third segment
of `type.button.<scale>.<prop>` as the viewport, so button typography was
hand-materialized in the sandbox.

**Per-domain outbound adapters:** new crates
`render-colors`, `render-typography`, `render-spacing`,
`render-layout-stage` — each implements `TokenRenderer` for its own domain's
"how" and delegates raw syntax output to the shared format renderers
(`render-css`/`-scss`/`-js`; the only permitted adapter → adapter dependency).
`ManifestRenderer` is now format-configurable and slim (WCAG contrast module
removed — accessibility belongs to the colors domain). `examples/storybook-dtcg`
gains a responsive `stage` domain (resolver + vps…vpxxl; formats
`[layout-stage, manifest]`) consumed by the new `StageSpecimen`; config schema +
`OutputFormat` accept `layout-stage`. Shared specimen styles now live in a single
global (non-module) `sb-variables.css` — the broken `@apply`/module-scoped
pattern was removed, and specimen TSX lint issues (incl. a conditionally-called
hook in `StageSpecimen`) fixed. `.github/agent-context/` docs updated to match.
**Open:** wire domain-aware renderer selection into `gecco build` — the
`domain|format` keys are registered in the container but the build still resolves
bare format names, and `Container::renderer`'s fallback branch is a no-op
duplicate lookup.

The Figma transformer is organized into private
foundation modules (colors, spacing, typography, viewports), with shared alias,
mapping, mode, and numeric handling. Missing configured collection names now
fail build/validate with available API names, before the failing domain writes
artifacts; no empty fallback outputs are generated. The Figma Storybook palette selects `Color Semantics`, with distinct
scale/shade identity in CSS and the manifest. Figma `spacing/none = 0px` is accepted
by the spacing handler; negative values remain invalid.

### Later (intentionally sparse)

- Multi-theme output (one domain per theme) via the public `transform_all_modes` API.
- Additional component render targets under consideration (Angular, Solid,
  possibly a Mitosis-style compile approach) — see `.github/agent-context/skills.md`
  vision section; none decided yet.
- Publish/report outbound ports (`TokenPublish`, `TokenReport`).
- CLI backlog: DTCG nested-serialization dedup, `#[allow(dead_code)]` cleanup.
- Typography ergonomics: validate scale names at generation; dynamic scale metadata in Storybook.
- Shared bare overlay primitive architecture (dialog bar, modal, cookie disclaimer, confirm dialog).
- Storybook ergonomics: replace modular-scale's manager DOM-scraping toolbar
  workaround with a supported, version-compatible Storybook API.
- Consider a shared DTCG/Figma Storybook preset/template when the intentionally
  identical example scaffolding becomes costly to maintain.

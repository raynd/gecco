# Active Task & Roadmap

> **Status:** All five existing token commands use application orchestration
> under ADRs 0002-0005; the CLI composes dependencies and presents results.
> Last full Rust workspace run: 272 passed, 1 intentionally ignored doc-test; strict
> application Clippy, release/package builds, both docs/rustdoc builds,
> example typechecks, 28 sandbox tests/build and 6 workflow regressions pass.
> Workspace Clippy completes with existing warnings. Twenty-five offline
> before/after command cases match (normalizing only added sink path context).
> Root lint and all three Storybook builds now pass. The shared swatch radius
> references `--color-swatch-border-radius` correctly. DTCG materialization now
> emits final newlines, with static/responsive/resolver regression checks.
> The 16 affected Figma JSON files received only final-newline formatting;
> every token value was preserved, and no live Figma build was run.
> Latest focused DTCG writer/CLI run: 53 tests passed; strict writer Clippy passes.
> Both offline example token builds pass. Existing workspace Clippy and
> Storybook chunk-size warnings are non-blocking. Release versions and publication
> outcomes are tracked in GitHub Releases and Actions.
> `examples/storybook-figma` requires `FIGMA_PAT`; file-based examples and
> local mock/in-process fixtures work offline. Detailed history lives in git
> log / commit messages; this file tracks current state only.

## Roadmap

### ✅ Complete (summary)

Layered crate layout with the `artx-<layer>-<role>-<subject>` naming
and port-driven build/validate/generate/convert/clean token use cases;
the tokens domain with its full adapter set (components adapters remain stub
scaffolds); the
Figma → DTCG normalization (real API only, on-disk materialization, unified
breakpoint/viewport resolution shared with the `file` source); the
`docs-consumer`/`docs-developer` split; the shared
`@raynd/artx-storybook-addons` package (specimens + grid/text-box-fit
controls) consumed by all three Storybook examples; one shared, per-package
Biome policy; and this `.github/agent-context`/`.notes` restructure (short AI jump-in vs.
longer human strategy, plus `skills.md`). Full dated history:
`git log --oneline`.

### 🔄 Active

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
into `build::build_project`. The old CLI generation/viewport modules move to
the scale adapter and application respectively. `TokenGenerator` remains a
pre-step before breakpoint reads; `BreakpointLoader` handles external optional
reads, and `RendererRegistry` exposes format lookup without the container.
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
`clean_project`. `container/commands.rs` composes their dependencies.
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
token CSS (`--artx-button-*`), `@layer artx.components` + `@scope` styles,
framework-agnostic state machine, `renderButtonText` / `renderButtonIcon` /
`renderButtonWithIcon`, Vite preview. Lint, typecheck, Vitest, Vite build and a
Chromium visual/interaction check pass. Open: component values are provisional
(Figma Button collections not ingested — needs a valid `FIGMA_PAT`); the CSS
projection in `crates/domain/tokens/src/ast/render.rs` treats the third segment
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
**Open:** wire domain-aware renderer selection into `artx build` — the
`domain|format` keys are registered in the container but the build still resolves
bare format names, and `Container::renderer`'s fallback branch is a no-op
duplicate lookup.

The Figma transformer is organized into private
foundation modules (colors, spacing, typography, breakpoints), with shared alias,
mapping, mode, and numeric handling. Missing configured collection names now
fail build/validate with available API names, before the failing domain writes
artifacts; no empty fallback outputs are generated. The Figma Storybook palette selects `Color Primitives`, with distinct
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

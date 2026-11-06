# Active Task & Roadmap

> **Status:** `cargo test --workspace` passes. The live Figma colors build,
> shared Storybook addons build/lint, and Figma Storybook build are verified.
> `examples/storybook-figma` requires `FIGMA_PAT` (no offline path); file-based
> examples build offline. Detailed history lives in git log /
> commit messages, not here — this file tracks current state only.

## Roadmap

### ✅ Complete (summary)

Hexagonal restructure with the `artx-<layer>-<role>-<subject>` crate naming;
the tokens domain with its full adapter set (components adapters remain stub
scaffolds); the
Figma → DTCG normalization (real API only, on-disk materialization, unified
breakpoint/viewport resolution shared with the `file` source); the
`docs-consumer`/`docs-developer` split; the shared
`@raynd/artx-storybook-addons` package (specimens + grid/text-box-fit
controls) consumed by all three Storybook examples; one shared, per-package
Biome policy; and this `.prompt`/`.notes` restructure (short AI jump-in vs.
longer human strategy, plus `skills.md`). Full dated history:
`git log --oneline`.

### 🔄 Active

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
hook in `StageSpecimen`) fixed. `.prompt/` docs updated to match.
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
  possibly a Mitosis-style compile approach) — see `.prompt/skills.md`
  vision section; none decided yet.
- Publish/report outbound ports (`TokenPublish`, `TokenReport`).
- CLI backlog: DTCG nested-serialization dedup, `#[allow(dead_code)]` cleanup.
- Typography ergonomics: validate scale names at generation; dynamic scale metadata in Storybook.
- Shared bare overlay primitive architecture (dialog bar, modal, cookie disclaimer, confirm dialog).
- Storybook ergonomics: replace modular-scale's manager DOM-scraping toolbar
  workaround with a supported, version-compatible Storybook API.
- Consider a shared DTCG/Figma Storybook preset/template when the intentionally
  identical example scaffolding becomes costly to maintain.

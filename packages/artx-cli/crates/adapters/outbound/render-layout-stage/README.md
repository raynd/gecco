# artx-adapter-render-layout-stage

Per-domain renderer for Artx's **stage** (layout) domain.

## Overview

This adapter implements the `TokenRenderer` port for the stage/layout domain —
one of Artx's per-domain renderers (the two-tier outbound model: shared format
renderers + one renderer per domain). Like its siblings (`-colors`, `-spacing`,
`-typography`), it currently delegates all syntax output to the shared
`artx-adapter-render-css`; it is the seam where stage-specific rendering logic
(grid structure, container classes) will accumulate.

**Formats:** `css` and `scss` only (both delegate to the CSS renderer — the
`scss` output is plain CSS, which is valid SCSS; no SCSS features are used yet).

**Output:** written under the domain's `output.directory` in a `css/` subdirectory
(`<filename>.<ext>`).

## Usage

Declare a shared `viewports` contract and the `layout-stage` format on a stage
domain in `artx.config.yaml`:

```yaml
domains:
  viewports:
    source:
      type: file
      config: ./src/tokens/viewports/viewports.json
    output:
      directory: viewports
      filename: viewports
      formats: [css, manifest]
    subject: viewport

  stage:
    source:
      type: file
      resolver: ./src/tokens/stage/stage.resolver.json
      viewport_modifier: viewport
    output:
      directory: stage
      filename: stage
      formats: [layout-stage, manifest]
    naming:
      static: "{prefix}-stage-{name}-{property}"
      working: "{prefix}-stage-{name}-{property}"
    subject: stage
```

See `examples/storybook-dtcg` for a full responsive example (base + vpxs/vpm/
vpl/vpxl/vpxxl viewport contexts, consumed by the `StageSpecimen` Storybook
addon).

## Notes

- The CLI container registers this renderer under `layout-stage|css` /
  `layout-stage|scss` (and the bare name `layout-stage`, which is how
  `artx build` selects it today).
- The hand-authored grid system the stage tokens were derived from lives in the
  repo-root `layout-container/` reference directory (gitignored; not part of any
  build).

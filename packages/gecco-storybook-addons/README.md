# @raynd/gecco-storybook-addons

Manifest-driven Storybook specimens and canvas inspection controls for Gecco
design-token examples. The package supports React 18 and 19 and has no
Storybook runtime dependency.

Story content is product-neutral: specimens do not display compiler names or
version badges. Generation dates remain visible; generator versions stay in
manifest metadata.

## Development

When modifying components in this package, rebuild before running examples:

```bash
pnpm build --filter @raynd/gecco-storybook-addons
```

## Quick Start

```tsx
import type { Preview } from "@storybook/react";
import {
  parseVerticalGridSize,
  typographyTextBoxGlobalType,
  verticalGridGlobalType,
  VerticalGridOverlay,
} from "@raynd/gecco-storybook-addons";

const preview: Preview = {
  globalTypes: {
    typographyTextBox: typographyTextBoxGlobalType,
    verticalGrid: verticalGridGlobalType,
  },
  decorators: [
    (Story, context) => (
      <VerticalGridOverlay
        size={parseVerticalGridSize(context.globals.verticalGrid)}
      >
        <Story />
      </VerticalGridOverlay>
    ),
  ],
};
```

Typography stories can use `isTextBoxFitEnabled(context.globals.typographyTextBox)`
to supply the `TypeSpecimen` text-box-fit state.

## Exports

### Specimens

- `ColorPalette` — Display color palettes from token manifests
- `SpacingScale` — Visualize spacing scales and tokens
- `TypeSpecimen` — Show typography specimens with text-box-fit control
- `SpacingSpecimen` — Demonstrate spacing tokens in action
- `StageSpecimen` — Layout stage debugging specimen
- `ViewportSpecimen` — Show the viewport contract, width ranges and active preview viewport

### Manifest Types

- `ColorPaletteManifest`, `SpacingScaleManifest`, `TypeSpecimenManifest`
- `SpacingSpecimenManifest`, `StageSpecimenManifest`
- `ViewportSpecimenManifest`

### Viewport Contract Story

All three examples provide `Foundation/Viewports/Contract`, importing
`build/viewports/manifest/viewports.manifest.json` directly. The specimen shows
minimum widths, exclusive next-range boundaries and CSS activation. Names,
widths and their order come from the manifest, not story configuration.

Wrap stories in `CurrentViewportProvider` to highlight the active row and show
the preview iframe dimensions. The examples already install this decorator;
`ViewportSpecimen` reuses it without adding another resize watcher.

### Global Types & Helpers

- `typographyTextBoxGlobalType`, `verticalGridGlobalType`
- `typographySpecGlobalType`, `spacingSpecGlobalType`
- `isTextBoxFitEnabled()`, `parseVerticalGridSize()`
- `isSpacingSpecVisible()`, `isTypographySpecVisible()`

### Components

- `VerticalGridOverlay` — Overlay vertical grid on canvas

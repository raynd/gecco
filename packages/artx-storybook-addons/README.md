# @raynd/artx-storybook-addons

Manifest-driven Storybook specimens and canvas inspection controls for Artx
design-token examples. The package supports React 18 and 19 and has no
Storybook runtime dependency.

## Development

When modifying components in this package, rebuild before running examples:

```bash
pnpm build --filter @raynd/artx-storybook-addons
```

## Quick Start

```tsx
import type { Preview } from "@storybook/react";
import {
  parseVerticalGridSize,
  typographyTextBoxGlobalType,
  verticalGridGlobalType,
  VerticalGridOverlay,
} from "@raynd/artx-storybook-addons";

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

### Manifest Types

- `ColorPaletteManifest`, `SpacingScaleManifest`, `TypeSpecimenManifest`
- `SpacingSpecimenManifest`, `StageSpecimenManifest`

### Global Types & Helpers

- `typographyTextBoxGlobalType`, `verticalGridGlobalType`
- `typographySpecGlobalType`, `spacingSpecGlobalType`
- `isTextBoxFitEnabled()`, `parseVerticalGridSize()`
- `isSpacingSpecVisible()`, `isTypographySpecVisible()`

### Components

- `VerticalGridOverlay` — Overlay vertical grid on canvas

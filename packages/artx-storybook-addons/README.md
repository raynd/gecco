# @raynd/artx-storybook-addons

Manifest-driven Storybook specimens and canvas inspection controls for Artx
design-token examples. The package supports React 18 and 19 and has no
Storybook runtime dependency.

```tsx
import type { Preview } from '@storybook/react';
import {
  parseVerticalGridSize,
  typographyTextBoxGlobalType,
  verticalGridGlobalType,
  VerticalGridOverlay,
} from '@raynd/artx-storybook-addons';

const preview: Preview = {
  globalTypes: {
    typographyTextBox: typographyTextBoxGlobalType,
    verticalGrid: verticalGridGlobalType,
  },
  decorators: [
    (Story, context) => (
      <VerticalGridOverlay size={parseVerticalGridSize(context.globals.verticalGrid)}>
        <Story />
      </VerticalGridOverlay>
    ),
  ],
};
```

Typography stories can use `isTextBoxFitEnabled(context.globals.typographyTextBox)`
to supply the `TypeSpecimen` text-box-fit state.

## Exports

- `TypeSpecimen`, `ColorPalette`, and `SpacingScale`, plus their manifest types
- `typographyTextBoxGlobalType` and `verticalGridGlobalType`
- `isTextBoxFitEnabled`, `parseVerticalGridSize`, and `VerticalGridOverlay`

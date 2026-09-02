import {
  parseVerticalGridSize,
  spacingSpecGlobalType,
  typographySpecGlobalType,
  typographyTextBoxGlobalType,
  VerticalGridOverlay,
  verticalGridGlobalType,
} from '@raynd/artx-storybook-addons';
import type { Preview } from '@storybook/react-vite';
import './root.index.css';
import './global.css';
// Real generated design tokens (artx build output, fetched live from Figma) —
// must be imported so specimens that style themselves via `var(--css-var)`
// (e.g. TypeSpecimen's font-size) resolve to actual values instead of
// silently inheriting.
import '@build/typography/css/typography.css';
import '@build/colors/css/colors.css';
import '@build/spacing/css/spacing.css';
import '@build/breakpoints/css/breakpoints.css';

const preview: Preview = {
  globalTypes: {
    typographySpec: typographySpecGlobalType,
    spacingSpec: spacingSpecGlobalType,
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
  parameters: {
    controls: {
      matchers: {
        color: /(background|color)$/i,
        date: /Date$/i,
      },
    },

    a11y: {
      // 'todo' - show a11y violations in the test UI only
      // 'error' - fail CI on a11y violations
      // 'off' - skip a11y checks entirely
      test: 'todo',
    },
    options: {
      storySort: {
        order: ['Foundation', 'Headless', 'Components'],
      },
    },
  },
};

export default preview;

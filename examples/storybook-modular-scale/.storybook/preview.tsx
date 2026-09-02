import {
  parseVerticalGridSize,
  spacingSpecGlobalType,
  typographySpecGlobalType,
  typographyTextBoxGlobalType,
  VerticalGridOverlay,
  verticalGridGlobalType,
} from '@raynd/artx-storybook-addons';
import type { Preview } from '@storybook/react-vite';
import { themes } from 'storybook/theming';

import '@/styles/root.index.css';
import '@/styles/global.css';
import '@build/typography/css/typography.css';
import '@build/colors/css/colors.css';
import '@build/spacing/css/spacing.css';

const preview: Preview = {
  globalTypes: {
    typographySpec: {
      ...typographySpecGlobalType,
    },
    spacingSpec: {
      ...spacingSpecGlobalType,
    },
    typographyTextBox: {
      ...typographyTextBoxGlobalType,
    },
    verticalGrid: {
      ...verticalGridGlobalType,
    },
  },
  decorators: [
    (Story, context) => (
      <VerticalGridOverlay size={parseVerticalGridSize(context.globals.verticalGrid)}>
        <Story />
      </VerticalGridOverlay>
    ),
  ],
  parameters: {
    docs: {
      theme: themes.light,
    },
    controls: {
      matchers: {
        color: /(background|color)$/i,
        date: /Date$/,
      },
    },
    a11y: {
      test: 'todo',
    },
  },
};

export default preview;

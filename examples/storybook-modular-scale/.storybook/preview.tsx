import {
  parseVerticalGridSize,
  typographyTextBoxGlobalType,
  VerticalGridOverlay,
  verticalGridGlobalType,
} from '@raynd/artx-storybook-addons';
import type { Preview } from '@storybook/react';
import { themes } from '@storybook/theming';

import '@/styles/root.index.css';
import '@/styles/global.css';
import '@build/typography/css/typography.css';
import '@build/responsive/css/responsive.css';
import '@build/colors/css/colors.css';
import '@build/spacing/css/spacing.css';
import '@build/spacing-responsive/css/spacing-responsive.css';

const preview: Preview = {
  globalTypes: {
    typographySpec: {
      name: 'Spec',
      description: 'Toggle typography value table in Foundation/Typography.',
      defaultValue: 'show',
      toolbar: {
        dynamicTitle: true,
        items: [
          { value: 'show', title: 'Spec on' },
          { value: 'hide', title: 'Spec off' },
        ],
      },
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
  },
};

export default preview;

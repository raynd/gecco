import {
  parseVerticalGridSize,
  typographyTextBoxGlobalType,
  VerticalGridOverlay,
  verticalGridGlobalType,
} from '@raynd/artx-storybook-addons';
import type { Preview } from '@storybook/react-vite';
import './root.index.css';
import './global.css';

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

import { parseVerticalGridSize, VerticalGridOverlay } from '@raynd/artx-storybook-addons';
import type { Preview } from '@storybook/react-vite';
import { themes } from 'storybook/theming';

import '@/styles/root.index.css';
import '@/styles/global.css';
import '@build/typography/css/typography.css';
import '@build/colors/css/colors.css';
import '@build/spacing/css/spacing.css';

const preview: Preview = {
  // Default values for the globals driving the artx toolbar tools (see
  // .storybook/manager.tsx). These aren't declared as `globalTypes` because
  // Storybook always renders every globalType's toolbar control on every
  // story with no way to scope it — the manager tools below register their
  // own per-story `match` instead, so `initialGlobals` is what seeds the
  // starting value for each.
  initialGlobals: {
    typographySpec: 'show',
    spacingSpec: 'show',
    typographyTextBox: 'off',
    verticalGrid: 'off',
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

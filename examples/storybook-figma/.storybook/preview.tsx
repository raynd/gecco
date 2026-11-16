import {
  CURRENT_VIEWPORT_GLOBALS,
  CurrentViewportProvider,
  getManifestViewports,
  parseVerticalGridSize,
  VerticalGridOverlay,
} from '@raynd/artx-storybook-addons';
import type { Preview } from '@storybook/react-vite';
import { useGlobals } from 'storybook/preview-api';
import './root.index.css';
import './global.css';
// Real generated design tokens (artx build output, fetched live from Figma) —
// must be imported so specimens that style themselves via `var(--css-var)`
// (e.g. TypeSpecimen's font-size) resolve to actual values instead of
// silently inheriting.
import '@build/typography/css/typography.css';
import '@build/colors/css/colors.css';
import '@build/spacing/css/spacing.css';
import '@build/viewports/css/viewports.css';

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
    [CURRENT_VIEWPORT_GLOBALS.name]: '',
    [CURRENT_VIEWPORT_GLOBALS.width]: 0,
    [CURRENT_VIEWPORT_GLOBALS.height]: 0,
  },
  decorators: [
    (Story, context) => {
      const [, updateGlobals] = useGlobals();

      return (
        <CurrentViewportProvider
          viewports={getManifestViewports(context.args)}
          onChange={({ name, width, height }) =>
            updateGlobals({
              [CURRENT_VIEWPORT_GLOBALS.name]: name ?? '',
              [CURRENT_VIEWPORT_GLOBALS.width]: width,
              [CURRENT_VIEWPORT_GLOBALS.height]: height,
            })
          }
        >
          <VerticalGridOverlay size={parseVerticalGridSize(context.globals.verticalGrid)}>
            <Story />
          </VerticalGridOverlay>
        </CurrentViewportProvider>
      );
    },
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
        order: [
          'Foundation',
          ['Viewports', 'Colors', 'Spacing', 'Typography', '*'],
          'Headless',
          'Components',
        ],
      },
    },
  },
};

export default preview;

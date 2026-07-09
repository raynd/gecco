import type { Preview } from '@storybook/react';

import '@/styles/root.index.css';
import '@/styles/global.css';
import '@build/typography/css/typography.css';
import '@build/colors/css/colors.css';
import '@build/spacing/css/spacing.css';

const preview: Preview = {
	parameters: {
		controls: {
			matchers: {
				color: /(background|color)$/i,
				date: /Date$/,
			},
		},
	},
};

export default preview;

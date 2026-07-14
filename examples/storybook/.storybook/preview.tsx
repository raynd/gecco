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
			name: 'Text box',
			description: 'Trim top/bottom text box space in typography specimen.',
			defaultValue: 'off',
			toolbar: {
				dynamicTitle: true,
				items: [
					{ value: 'off', title: 'Text box off' },
					{ value: 'on', title: 'Text box on' },
				],
			},
		},
		verticalGrid: {
			name: 'Grid',
			description: 'Overlay horizontal rhythm grid in the canvas.',
			defaultValue: 'off',
			toolbar: {
				dynamicTitle: true,
				items: [
					{ value: 'off', title: 'Grid off' },
					{ value: '2', title: '2px' },
					{ value: '3', title: '3px' },
					{ value: '4', title: '4px' },
					{ value: '5', title: '5px' },
					{ value: '6', title: '6px' },
					{ value: '8', title: '8px' },
					{ value: '10', title: '10px' },
					{ value: '12', title: '12px' },
					{ value: '14', title: '14px' },
					{ value: '16', title: '16px' },
					{ value: '20', title: '20px' },
					{ value: '24', title: '24px' },
				],
			},
		},
	},
	decorators: [
		(Story, context) => {
			const gridValue = context.globals.verticalGrid;
			const isEnabled = gridValue && gridValue !== 'off';
			const gridSize = Number(gridValue);

			return (
				<div style={{ position: 'relative' }}>
					{isEnabled && Number.isFinite(gridSize) && (
						<div
							aria-hidden="true"
							style={{
								position: 'absolute',
								inset: 0,
								pointerEvents: 'none',
								zIndex: 1,
								backgroundImage: `repeating-linear-gradient(to bottom, rgba(46, 52, 56, 0.16) 0, rgba(46, 52, 56, 0.16) 1px, transparent 1px, transparent ${gridSize}px)`,
							}}
						/>
					)}
					<div style={{ position: 'relative', zIndex: 0 }}>
						<Story />
					</div>
				</div>
			);
		},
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

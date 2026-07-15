import type { Meta } from '@storybook/react';
import { ColorPalette } from '../DesignTokens/ColorPalette';

type ColorsControlsConfig = Pick<
	Meta<typeof ColorPalette>,
	'argTypes' | 'parameters'
>;

export const colorsControlsConfig: ColorsControlsConfig = {
	argTypes: {
		manifest: { control: false, table: { disable: true } },
	},
	parameters: {
		controls: {
			exclude: ['manifest'],
		},
	},
};

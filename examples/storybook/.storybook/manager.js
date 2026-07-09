import { addons } from '@storybook/manager-api';
import { create } from '@storybook/theming/create';

const artxTheme = create({
	base: 'light',
	brandTitle: 'artx — Design Token System',
	brandTarget: '_self',

	// Typography
	fontBase: '"Inter", system-ui, sans-serif',
	fontCode: '"JetBrains Mono", "Fira Code", monospace',

	// Colors — ink palette
	colorPrimary: '#25408F',
	colorSecondary: '#25408F',

	// UI
	appBg: '#f8f8fa',
	appContentBg: '#ffffff',
	appBorderColor: '#e5e5ea',
	appBorderRadius: 6,

	// Text colors
	textColor: '#0a0a14',
	textInverseColor: '#ffffff',
	textMutedColor: '#6b6b7a',

	// Toolbar default and active colors
	barTextColor: '#4a4a5a',
	barSelectedColor: '#25408F',
	barHoverColor: '#25408F',
	barBg: '#ffffff',

	// Form colors
	inputBg: '#ffffff',
	inputBorder: '#d0d0da',
	inputTextColor: '#0a0a14',
	inputBorderRadius: 4,
});

addons.setConfig({
	theme: artxTheme,
});

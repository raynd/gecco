/**
 * Colors story — reads directly from the token manifest.
 * All hex values, WCAG contrast ratios, and CSS variable names come from
 * `build/colors/manifest/colors.manifest.json` — zero hardcoded data.
 *
 * Regenerate the manifest from `tokens/colors.json`.
 */

import colorsManifest from '@build/colors/manifest/colors.manifest.json';
import { ColorPalette, type ColorPaletteManifest } from '@raynd/gecco-storybook-addons';
import type { Meta, StoryObj } from '@storybook/react';
import { colorsControlsConfig } from './controls.config';

const manifest = colorsManifest as unknown as ColorPaletteManifest;

const meta = {
  title: 'Foundation/Colors',
  component: ColorPalette,
  ...colorsControlsConfig,
  parameters: {
    ...colorsControlsConfig.parameters,
    docs: {
      description: {
        component: `
Generated luxury ink/gold/neutral color palette.

All hex values and WCAG contrast ratios are read from
\`build/colors/manifest/colors.manifest.json\`.
Regenerate the artifacts from \`tokens/colors.json\` when the source changes.
			`,
      },
    },
  },
} satisfies Meta<typeof ColorPalette>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Palette: Story = {
  name: 'Color Palette',
  args: { manifest },
};

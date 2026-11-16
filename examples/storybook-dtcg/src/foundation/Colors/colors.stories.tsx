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
Ocean Blue Serenity & Monochrome Chic color palette.

All hex values and CSS variables are read from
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

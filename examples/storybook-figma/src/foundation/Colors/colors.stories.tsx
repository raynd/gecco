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
Primitive color palette — fetched live from Figma's Color Primitives collection and
compiled into token artifacts (this is the Figma-inbound parity example: everything
except the token source is identical to \`examples/storybook-dtcg\`).

All hex values and WCAG contrast ratios are read from
\`build/colors/manifest/colors.manifest.json\`.
Regenerate the artifacts from the configured Figma file with \`FIGMA_PAT\` set.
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

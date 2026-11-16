/**
 * Typography story — reads directly from the token manifest.
 * All values (font-size, line-height, viewport widths) come from
 * `build/typography/manifest/typography.manifest.json` — zero hardcoded data.
 *
 * Regenerate the manifest from DTCG JSON sources.
 */

import typographyManifest from '@build/typography/manifest/typography.manifest.json';
import {
  isTextBoxFitEnabled,
  isTypographySpecVisible,
  TypeSpecimen,
  type TypeSpecimenManifest,
} from '@raynd/gecco-storybook-addons';
import type { Meta, StoryObj } from '@storybook/react';
import { typographyControlsConfig } from './controls.config';

const manifest = typographyManifest as unknown as TypeSpecimenManifest;
const activeScaleName = manifest.scale?.name ?? 'custom';
const activeScaleRatio = manifest.scale?.ratio;

const meta = {
  title: 'Foundation/Typography',
  component: TypeSpecimen,
  ...typographyControlsConfig,
  parameters: {
    ...typographyControlsConfig.parameters,
    docs: {
      description: {
        component: `
Generated typography scale specimen.

Active scale: \`${activeScaleName}\`${activeScaleRatio ? ` (ratio ${activeScaleRatio})` : ''}.

All values are read from \`build/typography/manifest/typography.manifest.json\`.
Regenerate the artifacts from \`tokens/\` when the source files change.
				`,
      },
    },
  },
} satisfies Meta<typeof TypeSpecimen>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Typescales: Story = {
  name: 'Typescales',
  args: { manifest },
  render: (_, context) => (
    <TypeSpecimen
      manifest={manifest}
      showSpecValues={isTypographySpecVisible(context.globals.typographySpec)}
      enableTextBoxTrim={isTextBoxFitEnabled(context.globals.typographyTextBox)}
    />
  ),
};

import spacingScaleManifest from '@build/spacing/manifest/spacing.manifest.json';
import {
  isSpacingSpecVisible,
  SpacingSpecimen,
  type SpacingSpecimenManifest,
} from '@raynd/gecco-storybook-addons';
import type { Meta, StoryObj } from '@storybook/react';
import { spacingControlsConfig } from './controls.config';

const manifest = spacingScaleManifest as unknown as SpacingSpecimenManifest;

const meta = {
  title: 'Foundation/Spacing',
  component: SpacingSpecimen,
  ...spacingControlsConfig,
  parameters: {
    ...spacingControlsConfig.parameters,
    docs: {
      description: {
        component: `
Responsive spacing and layout dimensions — generated from Figma.

The Figma collection contains component spacing, grid dimensions, and the core
spacing scale. Groups are kept separate so values are compared within their
own context instead of against unrelated container widths.

All values are read from \`build/spacing/manifest/spacing.manifest.json\`.
Regenerate the artifacts to refresh them from the configured Figma file.
			`,
      },
    },
  },
} satisfies Meta<typeof SpacingSpecimen>;

export default meta;
type Story = StoryObj<typeof meta>;

export const SpaceScale: Story = {
  name: 'Space Scale',
  args: { manifest },
  render: (args, context) => (
    <SpacingSpecimen {...args} showSpecValues={isSpacingSpecVisible(context.globals.spacingSpec)} />
  ),
};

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
Responsive spacing scale — generated from a DTCG 2025.10 resolver.

Each step scales per viewport (base \`vpxs\` → \`vpxxl\`) via separate token files,
the DTCG-recommended alternative to embedding responsive logic in a token value.

All values are read from \`build/spacing/manifest/spacing.manifest.json\`.
Regenerate the artifacts from \`tokens/spacing/\` when the source files change.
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

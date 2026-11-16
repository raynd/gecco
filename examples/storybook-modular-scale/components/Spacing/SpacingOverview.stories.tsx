/**
 * Spacing story — reads directly from the token manifest.
 * All spacing values, rem/px equivalents, and CSS variable names come from
 * `build/spacing/manifest/spacing.manifest.json` — zero hardcoded data.
 *
 * Regenerate the manifest from `tokens/spacing.json`.
 */

import spacingManifest from '@build/spacing/manifest/spacing.manifest.json';
import {
  isSpacingSpecVisible,
  SpacingSpecimen,
  type SpacingSpecimenManifest,
} from '@raynd/gecco-storybook-addons';
import type { Meta, StoryObj } from '@storybook/react';
import { spacingControlsConfig } from './controls.config';

const manifest = spacingManifest as unknown as SpacingSpecimenManifest;

const meta = {
  title: 'Foundation/Spacing',
  component: SpacingSpecimen,
  ...spacingControlsConfig,
  parameters: {
    ...spacingControlsConfig.parameters,
    docs: {
      description: {
        component: `
Generated 4px base linear spacing scale.

All values are read from \`build/spacing/manifest/spacing.manifest.json\`.
Regenerate the artifacts from \`tokens/spacing.json\` when the source changes.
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

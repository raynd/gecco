import viewportManifest from '@build/viewports/manifest/viewports.manifest.json';
import { ViewportSpecimen } from '@raynd/gecco-storybook-addons';
import type { Meta, StoryObj } from '@storybook/react';

const meta = {
  title: 'Foundation/Viewports',
  component: ViewportSpecimen,
  tags: ['!autodocs'],
  args: { manifest: viewportManifest },
  parameters: { controls: { disable: true } },
} satisfies Meta<typeof ViewportSpecimen>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Contract: Story = {};

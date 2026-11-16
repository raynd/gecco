// Load the generated stage manifest.
import stageManifestRaw from '@build/stage/manifest/stage.manifest.json';
import { StageSpecimen, type StageSpecimenManifest } from '@raynd/gecco-storybook-addons';
import type { Meta, StoryObj } from '@storybook/react';

const manifest = stageManifestRaw as unknown as StageSpecimenManifest;

const meta = {
  title: 'Foundation/Layout/Stage',
  component: StageSpecimen,
  args: {
    manifest,
  },
  parameters: {
    docs: {
      description: {
        component: `
Stage layout dimensions — generated from a DTCG 2025.10 resolver.

The StageSpecimen component visualizes responsive stage containers and their
CSS custom properties across different viewports.

### Usage

Add the CSS variables to your grid template:

\`\`\`css
.grid {
  display: grid;
  grid-template-columns: [fullwidth-start] calc(50vw - var(--ds-stage-base-half) - var(--ds-stage-breakout)) [breakout-start] var(--ds-stage-breakout) [base-start] var(--ds-stage-read) [read-start] 1fr [read-end] var(--ds-stage-read) [base-end] var(--ds-stage-breakout) [breakout-end] calc(50vw - var(--ds-stage-base-half) - var(--ds-stage-breakout)) [fullwidth-end];
}
\`\`\`

### Container Classes

- \`.fullwidth\` — Full viewport width
- \`.breakout\` — Extended content with small side margins (mobile)
- \`.base\` — Standard container width
- \`.read\` — Narrow content column for reading

Each class sets \`grid-column\` to align content with the stage grid.
`,
      },
    },
  },
} satisfies Meta<typeof StageSpecimen>;

export default meta;

type Story = StoryObj<typeof StageSpecimen>;

export const Stage: Story = {
  render: (args) => <StageSpecimen {...args} />,
};

import type { SpacingScale } from '@raynd/artx-storybook-addons';
import type { Meta } from '@storybook/react';

type SpacingControlsConfig = Pick<Meta<typeof SpacingScale>, 'argTypes' | 'parameters'>;

export const spacingControlsConfig: SpacingControlsConfig = {
  argTypes: {
    manifest: { control: false, table: { disable: true } },
  },
  parameters: {
    controls: {
      exclude: ['manifest'],
    },
  },
};

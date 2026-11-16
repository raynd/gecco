import type { ColorPalette } from '@raynd/gecco-storybook-addons';
import type { Meta } from '@storybook/react';

type ColorsControlsConfig = Pick<Meta<typeof ColorPalette>, 'argTypes' | 'parameters'>;

export const colorsControlsConfig: ColorsControlsConfig = {
  argTypes: {
    manifest: { control: false, table: { disable: true } },
  },
  parameters: {
    controls: {
      exclude: ['manifest'],
    },
  },
};

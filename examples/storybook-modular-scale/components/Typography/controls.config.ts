import type { TypeSpecimen } from '@raynd/gecco-storybook-addons';
import type { Meta } from '@storybook/react';

type TypographyControlsConfig = Pick<Meta<typeof TypeSpecimen>, 'argTypes' | 'parameters'>;

export const typographyControlsConfig: TypographyControlsConfig = {
  argTypes: {
    manifest: { control: false, table: { disable: true } },
    showSpecValues: { control: false, table: { disable: true } },
    enableTextBoxTrim: { control: false, table: { disable: true } },
  },
  parameters: {
    controls: {
      exclude: ['manifest', 'showSpecValues', 'enableTextBoxTrim'],
    },
  },
};

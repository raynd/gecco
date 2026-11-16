import type { TypeSpecimen } from '@raynd/gecco-storybook-addons';
import type { Meta } from '@storybook/react';

export const argTypes: Meta<typeof TypeSpecimen>['argTypes'] = {
  manifest: { table: { disable: false } },
  showSpecValues: { table: { disable: true } },
  enableTextBoxTrim: { table: { disable: true } },
};

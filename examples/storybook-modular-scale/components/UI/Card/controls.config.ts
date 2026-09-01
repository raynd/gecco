import type { Meta } from '@storybook/react';
import type { Card } from './Card';

type CardControlsConfig = Pick<Meta<typeof Card>, 'argTypes' | 'args'>;

export const cardControlsConfig: CardControlsConfig = {
  argTypes: {
    variant: {
      control: 'select',
      options: ['default', 'elevated', 'outlined', 'tinted'],
    },
    compact: { control: 'boolean' },
  },
  args: {
    variant: 'default',
  },
};

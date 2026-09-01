import type { Meta } from '@storybook/react';
import type { Badge } from './Badge';

type BadgeControlsConfig = Pick<Meta<typeof Badge>, 'argTypes' | 'args'>;

export const badgeControlsConfig: BadgeControlsConfig = {
  argTypes: {
    variant: {
      control: 'select',
      options: ['default', 'brand', 'accent', 'success', 'error', 'warning', 'info'],
    },
    dot: { control: 'boolean' },
    children: { control: 'text' },
  },
  args: {
    children: 'Badge',
    variant: 'default',
  },
};

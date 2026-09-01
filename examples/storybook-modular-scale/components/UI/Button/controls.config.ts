import type { Meta } from '@storybook/react';
import type { Button } from './Button';

type ButtonControlsConfig = Pick<Meta<typeof Button>, 'argTypes' | 'args'>;

export const buttonControlsConfig: ButtonControlsConfig = {
  argTypes: {
    variant: {
      control: 'select',
      options: ['primary', 'secondary', 'ghost', 'destructive'],
    },
    size: { control: 'select', options: ['sm', 'md', 'lg'] },
    disabled: { control: 'boolean' },
    block: { control: 'boolean' },
    children: { control: 'text' },
  },
  args: {
    children: 'Button',
    variant: 'primary',
    size: 'md',
  },
};

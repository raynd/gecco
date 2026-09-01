/**
 * Button story — all styles sourced from artx CSS custom properties.
 * No hardcoded colours or spacing — every value comes from build/
 */
import type { Meta, StoryObj } from '@storybook/react';
import { Button } from './Button';
import storyStyles from './Button.stories.module.scss';
import { ButtonWithIcon } from './ButtonWithIcon';
import { buttonControlsConfig } from './controls.config';
import { IconButton } from './IconButton';

const meta = {
  title: 'Components/Button',
  component: Button,
  ...buttonControlsConfig,
  parameters: {
    docs: {
      description: {
        component: `
Primitive button component. Every colour, size, and spacing value is sourced
from artx CSS custom properties — e.g. \`--ds-color-ink-700\`, \`--ds-space-5-value\`.

Run \`artx build\` and the component updates automatically.
				`,
      },
    },
  },
} satisfies Meta<typeof Button>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Default: Story = {};

export const AllVariants: Story = {
  name: 'All variants',
  render: () => (
    <div className={storyStyles.row}>
      <Button variant="primary">Primary</Button>
      <Button variant="secondary">Secondary</Button>
      <Button variant="ghost">Ghost</Button>
      <Button variant="destructive">Destructive</Button>
    </div>
  ),
};

export const AllSizes: Story = {
  name: 'All sizes',
  render: () => (
    <div className={storyStyles.row}>
      <Button size="sm">Small</Button>
      <Button size="md">Medium</Button>
      <Button size="lg">Large</Button>
    </div>
  ),
};

export const DisabledState: Story = {
  name: 'Disabled',
  render: () => (
    <div className={storyStyles.row}>
      <Button variant="primary" disabled>
        Primary
      </Button>
      <Button variant="secondary" disabled>
        Secondary
      </Button>
      <Button variant="ghost" disabled>
        Ghost
      </Button>
      <Button variant="destructive" disabled>
        Destructive
      </Button>
    </div>
  ),
};

export const WithIcon: Story = {
  name: 'With icon',
  render: () => (
    <div className={storyStyles.row}>
      <ButtonWithIcon icon="arrow-right">Continue</ButtonWithIcon>
      <ButtonWithIcon icon="plus" iconPlacement="start" variant="secondary">
        Add to cart
      </ButtonWithIcon>
      <ButtonWithIcon icon="chevron-down" variant="ghost">
        Filter
      </ButtonWithIcon>
    </div>
  ),
};

export const IconOnly: Story = {
  name: 'Icon only',
  render: () => (
    <div className={storyStyles.row}>
      <IconButton icon="plus" aria-label="Add item" />
      <IconButton icon="close" aria-label="Close modal" variant="secondary" />
      <IconButton icon="chevron-down" aria-label="Open menu" variant="ghost" size="lg" />
    </div>
  ),
};

export const TokenSource: Story = {
  name: 'Token source',
  parameters: {
    docs: {
      description: {
        story: 'The CSS variables powering these buttons — all from `artx build`.',
      },
    },
  },
  render: () => (
    <div className={storyStyles.stack}>
      <Button variant="primary">--ds-color-ink-700 background</Button>
      <div className={storyStyles.tokenPanel}>
        {[
          'background:    var(--ds-color-ink-700)',
          'border-color:  var(--ds-color-ink-700)',
          'color:         var(--app-color-on-strong)',
          'padding-block: var(--ds-space-2-value)',
          'padding-inline:var(--ds-space-5-value)',
          'font-family:   var(--ds-type-font-family-sans)',
          'font-weight:   var(--app-type-button-weight)',
        ].map((line) => (
          <div key={line}>{line}</div>
        ))}
      </div>
    </div>
  ),
};

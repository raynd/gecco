/**
 * Badge story — all styles sourced from artx CSS custom properties.
 */
import type { Meta, StoryObj } from '@storybook/react';
import { Badge } from './Badge';
import { badgeControlsConfig } from './controls.config';

const meta = {
  title: 'Components/Badge',
  component: Badge,
  ...badgeControlsConfig,
  parameters: {
    docs: {
      description: {
        component: `
Status and label indicator. Colours map directly to the artx semantic and brand
palette — \`--ds-color-ink-*\`, \`--ds-color-gold-*\`, \`--ds-color-semantic-*\`.
				`,
      },
    },
  },
} satisfies Meta<typeof Badge>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Default: Story = {};

export const AllVariants: Story = {
  name: 'All variants',
  render: () => (
    <div style={{ display: 'flex', flexWrap: 'wrap', gap: '0.5rem', alignItems: 'center' }}>
      <Badge variant="default">Default</Badge>
      <Badge variant="brand">Brand</Badge>
      <Badge variant="accent">Accent</Badge>
      <Badge variant="success">Success</Badge>
      <Badge variant="error">Error</Badge>
      <Badge variant="warning">Warning</Badge>
      <Badge variant="info">Info</Badge>
    </div>
  ),
};

export const DotIndicators: Story = {
  name: 'Dot indicators',
  render: () => (
    <div style={{ display: 'flex', flexWrap: 'wrap', gap: '0.75rem', alignItems: 'center' }}>
      {(['default', 'brand', 'accent', 'success', 'error', 'warning', 'info'] as const).map((v) => (
        <div
          key={v}
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: '0.4rem',
            fontSize: '0.8rem',
            color: 'var(--ds-color-neutral-700)',
          }}
        >
          <Badge variant={v} dot />
          {v}
        </div>
      ))}
    </div>
  ),
};

export const InContext: Story = {
  name: 'In context',
  render: () => (
    <div
      style={{
        display: 'flex',
        flexDirection: 'column',
        gap: '0.75rem',
        maxWidth: 'var(--app-story-max-sm)',
      }}
    >
      {[
        { label: 'artx v0.9.1', badge: 'brand', text: 'Brand' },
        { label: 'Golden Ratio preset', badge: 'accent', text: 'New' },
        { label: 'renderer-storybook', badge: 'default', text: 'Planned' },
        { label: 'Dark mode tokens', badge: 'info', text: 'Epic' },
      ].map(({ label, badge, text }) => (
        <div
          key={label}
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
            padding: 'var(--ds-space-3-value) var(--ds-space-4-value)',
            borderRadius: 'var(--app-radius-md)',
            border: 'var(--app-border-width-1) solid var(--ds-color-neutral-200)',
            background: 'var(--app-color-surface-0)',
            fontSize: '0.875rem',
            color: 'var(--ds-color-neutral-800)',
          }}
        >
          {label}
          <Badge variant={badge as never}>{text}</Badge>
        </div>
      ))}
    </div>
  ),
};

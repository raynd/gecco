/**
 * Card story — all styles sourced from artx CSS custom properties.
 */
import type { Meta, StoryObj } from '@storybook/react';
import { Badge } from '../Badge';
import { Button } from '../Button';
import { Card } from './Card';
import { cardControlsConfig } from './controls.config';

const meta = {
  title: 'Components/Card',
  component: Card,
  ...cardControlsConfig,
  parameters: {
    docs: {
      description: {
        component: `
Surface container component. Padding, border, shadow, and background all
use artx CSS custom properties — \`--ds-space-*\`, \`--ds-color-neutral-*\`,
\`--ds-color-ink-*\`.
				`,
      },
    },
  },
} satisfies Meta<typeof Card>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Default: Story = {
  render: (args) => (
    <Card {...args} style={{ maxWidth: 'var(--app-story-max-sm)' }}>
      <p style={{ fontSize: '0.875rem', color: 'var(--ds-color-neutral-700)', margin: 0 }}>
        A basic card surface. Padding and border come from artx spacing and colour tokens.
      </p>
    </Card>
  ),
};

export const AllVariants: Story = {
  name: 'All variants',
  render: () => (
    <div style={{ display: 'grid', gridTemplateColumns: 'repeat(2, 1fr)', gap: '1.5rem' }}>
      {(['default', 'elevated', 'outlined', 'tinted'] as const).map((variant) => (
        <Card key={variant} variant={variant}>
          <div
            style={{
              fontSize: '0.7rem',
              fontWeight: 700,
              letterSpacing: '0.06em',
              textTransform: 'uppercase',
              color: 'var(--ds-color-neutral-500)',
              marginBottom: 'var(--ds-space-2-value)',
            }}
          >
            {variant}
          </div>
          <p style={{ fontSize: '0.8rem', color: 'var(--ds-color-neutral-600)', margin: 0 }}>
            Spacing:{' '}
            <code style={{ fontFamily: 'var(--ds-type-font-family-mono)' }}>
              --ds-space-6-value
            </code>
          </p>
        </Card>
      ))}
    </div>
  ),
};

export const WithHeaderFooter: Story = {
  name: 'With header + footer',
  render: () => (
    <Card
      variant="elevated"
      style={{ maxWidth: 'var(--app-story-max-md)' }}
      header={
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
          <span>Token Summary</span>
          <Badge variant="brand">artx build</Badge>
        </div>
      }
      footer={
        <div style={{ display: 'flex', justifyContent: 'flex-end', gap: '0.5rem' }}>
          <Button variant="ghost" size="sm">
            Cancel
          </Button>
          <Button variant="primary" size="sm">
            Publish
          </Button>
        </div>
      }
    >
      <p
        style={{
          fontSize: '0.875rem',
          color: 'var(--ds-color-neutral-700)',
          margin: '0 0 var(--ds-space-4-value)',
        }}
      >
        6 typography steps · 31 colour tokens · 13 spacing steps
      </p>
      <div style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap' }}>
        <Badge variant="success">CSS generated</Badge>
        <Badge variant="success">Manifest generated</Badge>
        <Badge variant="accent">Golden Ratio</Badge>
      </div>
    </Card>
  ),
};

export const TokenDriven: Story = {
  name: 'Token-driven layout',
  parameters: {
    docs: {
      description: {
        story:
          'A card layout entirely composed with artx CSS variables — typography, spacing, and colour.',
      },
    },
  },
  render: () => (
    <Card variant="elevated" style={{ maxWidth: 'var(--app-story-max-lg)' }}>
      <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--ds-space-4-value)' }}>
        <div>
          <div
            style={{
              fontFamily: 'var(--ds-type-font-family-sans)',
              fontSize: 'var(--ds-type-h3-font-size)',
              fontWeight: 700,
              color: 'var(--ds-color-ink-900)',
              lineHeight: 1.2,
              marginBottom: 'var(--ds-space-2-value)',
            }}
          >
            Design to code
          </div>
          <p
            style={{
              fontFamily: 'var(--ds-type-font-family-sans)',
              fontSize: 'var(--ds-type-body-font-size)',
              color: 'var(--ds-color-neutral-600)',
              lineHeight: 'var(--ds-type-body-line-height)',
              margin: 0,
            }}
          >
            artx transforms DTCG design tokens into CSS custom properties, manifests, and — in a
            future release — Storybook stories.
          </p>
        </div>
        <div
          style={{
            display: 'flex',
            gap: 'var(--ds-space-2-value)',
            paddingTop: 'var(--ds-space-3-value)',
            borderTop: 'var(--app-border-width-1) solid var(--ds-color-neutral-100)',
          }}
        >
          <Button variant="primary" size="sm">
            Get started
          </Button>
          <Button variant="ghost" size="sm">
            Learn more
          </Button>
        </div>
      </div>
    </Card>
  ),
};

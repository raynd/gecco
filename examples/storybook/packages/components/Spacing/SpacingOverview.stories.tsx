/**
 * Spacing story — placeholder until Phase 4.
 *
 * Phase 4 will replace this with a sophisticated story that reads from
 * the artx manifest JSON (`build/manifest/spacing.manifest.json`),
 * rendering each step as a visual ruler with rem/px values.
 */
import type { Meta, StoryObj } from '@storybook/react';

const steps = [1, 2, 3, 4, 5, 6, 8, 10, 12, 16, 20, 24, 32];

const Placeholder = () => (
  <div style={{ fontFamily: 'var(--ds-type-font-family-sans)', padding: '2rem' }}>
    <p style={{ color: 'var(--ds-color-neutral-500)', fontSize: '0.875rem', marginBottom: '2rem' }}>
      ⏳ Spacing story coming in Phase 4 — will read from artx manifest with visual ruler.
    </p>
    <div style={{ display: 'flex', flexDirection: 'column', gap: '8px' }}>
      {steps.map((step) => (
        <div key={step} style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
          <span style={{ fontSize: '0.75rem', fontFamily: 'var(--ds-type-font-family-mono)', color: 'var(--ds-color-neutral-500)', width: '72px', textAlign: 'right', flexShrink: 0 }}>
            --ds-space-{step}
          </span>
          <div style={{
            height: '20px',
            width: `var(--ds-space-${step})`,
            background: 'var(--ds-color-ink-700)',
            borderRadius: '2px',
            flexShrink: 0,
          }} />
        </div>
      ))}
    </div>
  </div>
);

const meta = {
  title: 'Foundation/Spacing',
  component: Placeholder,
  parameters: {
    options: { showPanel: false },
  },
} satisfies Meta<typeof Placeholder>;

export default meta;
type Story = StoryObj<typeof meta>;

export const SpaceScale: Story = {
  name: 'Space Scale',
};

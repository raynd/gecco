/**
 * Typography story — placeholder until Phase 4.
 *
 * Phase 4 will replace this with a sophisticated story that reads directly
 * from the artx manifest JSON (`build/manifest/typography.manifest.json`),
 * rendering each type scale step with metrics overlay and live CSS var values.
 */
import type { Meta, StoryObj } from '@storybook/react';

const Placeholder = () => (
  <div style={{ fontFamily: 'var(--ds-type-font-family-sans)', padding: '2rem' }}>
    <p style={{ color: 'var(--ds-color-neutral-500)', fontSize: '0.875rem', marginBottom: '2rem' }}>
      ⏳ Typography story coming in Phase 4 — will read from artx manifest.
    </p>
    {(['display', 'h1', 'h2', 'h3', 'h4', 'body', 'small', 'caption', 'label'] as const).map((step) => (
      <div key={step} style={{ marginBottom: '1.5rem', borderBottom: '1px solid var(--ds-color-neutral-200)', paddingBottom: '1rem' }}>
        <span style={{ fontSize: '0.75rem', fontFamily: 'var(--ds-type-font-family-mono)', color: 'var(--ds-color-neutral-500)', display: 'block', marginBottom: '0.5rem' }}>
          --ds-type-{step}-font-size
        </span>
        <span style={{
          display: 'block',
          fontSize: `var(--ds-type-${step}-font-size)`,
          lineHeight: `var(--ds-type-${step}-line-height)`,
          fontWeight: `var(--ds-type-${step}-font-weight)` as any,
          letterSpacing: `var(--ds-type-${step}-letter-spacing)`,
        }}>
          The quick brown fox jumps over the lazy dog
        </span>
      </div>
    ))}
  </div>
);

const meta = {
  title: 'Foundation/Typography',
  component: Placeholder,
  parameters: {
    options: { showPanel: false },
  },
} satisfies Meta<typeof Placeholder>;

export default meta;
type Story = StoryObj<typeof meta>;

export const TypeScale: Story = {
  name: 'Type Scale',
};

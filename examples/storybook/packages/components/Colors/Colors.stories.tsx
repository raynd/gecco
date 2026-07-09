/**
 * Colors story — placeholder until Phase 4.
 *
 * Phase 4 will replace this with a sophisticated story that reads from
 * the artx manifest JSON (`build/manifest/colors.manifest.json`),
 * rendering each palette swatch with WCAG contrast badges.
 */
import type { Meta, StoryObj } from '@storybook/react';

const swatches = [
  { label: 'ink', shades: [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950] },
  { label: 'gold', shades: [100, 200, 300, 400, 500, 600, 700] },
  { label: 'neutral', shades: [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950] },
];

const Placeholder = () => (
  <div style={{ fontFamily: 'var(--ds-type-font-family-sans)', padding: '2rem' }}>
    <p style={{ color: 'var(--ds-color-neutral-500)', fontSize: '0.875rem', marginBottom: '2rem' }}>
      ⏳ Colors story coming in Phase 4 — will read from artx manifest with WCAG badges.
    </p>
    {swatches.map(({ label, shades }) => (
      <div key={label} style={{ marginBottom: '2rem' }}>
        <h3 style={{ fontSize: '0.875rem', fontWeight: 600, textTransform: 'uppercase', letterSpacing: '0.08em', color: 'var(--ds-color-neutral-600)', margin: '0 0 0.75rem' }}>
          {label}
        </h3>
        <div style={{ display: 'flex', gap: '4px' }}>
          {shades.map((shade) => (
            <div key={shade} style={{ flex: 1 }}>
              <div style={{
                height: '48px',
                borderRadius: '4px',
                background: `var(--ds-color-${label}-${shade})`,
                border: '1px solid rgba(0,0,0,0.06)',
              }} />
              <div style={{ fontSize: '0.65rem', marginTop: '4px', color: 'var(--ds-color-neutral-600)', textAlign: 'center' }}>{shade}</div>
            </div>
          ))}
        </div>
      </div>
    ))}
  </div>
);

const meta = {
  title: 'Foundation/Colors',
  component: Placeholder,
  parameters: {
    options: { showPanel: false },
  },
} satisfies Meta<typeof Placeholder>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Palette: Story = {
  name: 'Color Palette',
};

/**
 * Button story — all styles sourced from artx CSS custom properties.
 * No hardcoded colours or spacing — every value comes from build/
 */
import type { Meta, StoryObj } from '@storybook/react';
import { Button } from './Button';

const meta = {
	title: 'Components/Button',
	component: Button,
	parameters: {
		layout: 'padded',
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
} satisfies Meta<typeof Button>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Default: Story = {};

export const AllVariants: Story = {
	name: 'All variants',
	render: () => (
		<div style={{ display: 'flex', flexWrap: 'wrap', gap: '1rem', alignItems: 'center' }}>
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
		<div style={{ display: 'flex', flexWrap: 'wrap', gap: '1rem', alignItems: 'center' }}>
			<Button size="sm">Small</Button>
			<Button size="md">Medium</Button>
			<Button size="lg">Large</Button>
		</div>
	),
};

export const DisabledState: Story = {
	name: 'Disabled',
	render: () => (
		<div style={{ display: 'flex', flexWrap: 'wrap', gap: '1rem', alignItems: 'center' }}>
			<Button variant="primary" disabled>Primary</Button>
			<Button variant="secondary" disabled>Secondary</Button>
			<Button variant="ghost" disabled>Ghost</Button>
			<Button variant="destructive" disabled>Destructive</Button>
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
		<div style={{ display: 'flex', flexDirection: 'column', gap: '1.5rem' }}>
			<Button variant="primary">--ds-color-ink-700 background</Button>
			<div
				style={{
					fontFamily: 'var(--ds-type-font-family-mono)',
					fontSize: '0.75rem',
					color: 'var(--ds-color-neutral-600)',
					lineHeight: 1.8,
					background: 'var(--ds-color-neutral-50)',
					border: 'var(--app-border-width-1) solid var(--ds-color-neutral-200)',
					borderRadius: 'var(--app-radius-button)',
					padding: '1rem',
				}}
			>
				{[
					'background:    var(--ds-color-ink-700)',
					'border-color:  var(--ds-color-ink-700)',
					'color:         var(--app-color-on-strong)',
					'padding:       var(--ds-space-2-value) var(--ds-space-5-value)',
					'font-family:   var(--ds-type-font-family-sans)',
					'font-weight:   600',
				].map(line => (
					<div key={line}>{line}</div>
				))}
			</div>
		</div>
	),
};

import responsiveManifest from '@build/typography/manifest/typography.manifest.json';
import {
  isTextBoxFitEnabled,
  isTypographySpecVisible,
  TypeSpecimen,
  type TypeSpecimenManifest,
} from '@raynd/gecco-storybook-addons';
import type { Meta, StoryObj } from '@storybook/react';
import { argTypes } from './controls.config';

const manifest = responsiveManifest as unknown as TypeSpecimenManifest;

const meta = {
  title: 'Foundation/Typography',
  component: TypeSpecimen,
  tags: ['!autodocs'],
  argTypes,
  args: {
    manifest,
  },
} satisfies Meta<typeof TypeSpecimen>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Typescales: Story = {
  name: 'Typescales',
  render: (args, context) => (
    <TypeSpecimen
      {...args}
      showSpecValues={isTypographySpecVisible(context.globals.typographySpec)}
      enableTextBoxTrim={isTextBoxFitEnabled(context.globals.typographyTextBox)}
    />
  ),
};

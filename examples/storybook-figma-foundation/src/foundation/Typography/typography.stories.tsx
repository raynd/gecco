import type { Meta, StoryObj } from "@storybook/react";
import type { TypeSpecimenManifest } from "@storybook-ui/TypeSpecimen";
import { TypeSpecimen } from "@storybook-ui/TypeSpecimen";
import { argTypes } from "./controls.config";
import responsiveManifest from "@build/typography/manifest/typography.manifest.json";

const manifest = responsiveManifest as unknown as TypeSpecimenManifest;

const meta = {
  title: "Foundation/Typography",
  component: TypeSpecimen,
  tags: ["!autodocs"],
  argTypes,
  args: {
    manifest,
  },
} satisfies Meta<typeof TypeSpecimen>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Typescales: Story = {
  name: "Typescales",
  render: (args, context) => (
    <TypeSpecimen
      {...args}
      showSpecValues={context.globals.typographySpec !== "hide"}
      enableTextBoxTrim={context.globals.typographyTextBox === "on"}
    />
  ),
};

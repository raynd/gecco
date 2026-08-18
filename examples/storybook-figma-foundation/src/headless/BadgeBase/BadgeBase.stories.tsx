import type { Meta, StoryObj } from "@storybook/react";
import { BadgeBase } from "./BadgeBase";
import { controlsConfig } from "./controls.config";

const meta = {
  title: "Headless/BadgeBase",
  component: BadgeBase,
  ...controlsConfig,
} satisfies Meta<typeof BadgeBase>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Story: Story = {
  name: "BadgeBase",
  render: () => <BadgeBase>Badge Base</BadgeBase>,
};

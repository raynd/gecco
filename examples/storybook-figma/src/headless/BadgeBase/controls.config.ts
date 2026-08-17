import type { Meta } from "@storybook/react";
import { BadgeBase } from "./BadgeBase";

type BadgeControlsConfig = Pick<Meta<typeof Badge>, "argTypes" | "args">;

export const controlsConfig: BadgeControlsConfig = {
	argTypes: {},
	args: {},
};

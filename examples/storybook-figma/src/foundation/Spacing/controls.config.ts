import type { Meta } from "@storybook/react";
import { SpacingScale } from "@storybook-ui/SpacingScale";

type SpacingControlsConfig = Pick<
	Meta<typeof SpacingScale>,
	"argTypes" | "parameters"
>;

export const spacingControlsConfig: SpacingControlsConfig = {
	argTypes: {
		manifest: { control: false, table: { disable: true } },
	},
	parameters: {
		controls: {
			exclude: ["manifest"],
		},
	},
};

import type { Meta } from "@storybook/react";
import { TypeSpecimen } from "@storybook-ui/TypeSpecimen";

export const argTypes: Meta<typeof TypeSpecimen>["argTypes"] = {
	manifest: { table: { disable: false } },
	showSpecValues: { table: { disable: true } },
	enableTextBoxTrim: { table: { disable: true } },
};

/**
 * Responsive Typography story — DTCG file/mode (resolver) approach.
 *
 * Unlike the modular-scale `Typography` story (which uses an artx `generate`
 * block), this specimen is composed purely from separate DTCG token files:
 * a mobile-first base plus one override file per viewport, wired together by
 * a DTCG 2025.10 resolver document (`tokens/typography/typography.resolver.json`).
 *
 * This is the DTCG-recommended alternative to embedding responsive conditions
 * inside a single token value. Values are read from
 * `build/responsive/manifest/responsive.manifest.json` — zero hardcoded data.
 *
 * Run `artx build` to regenerate the manifest from the resolver + token files.
 */

import responsiveManifest from '@build/responsive/manifest/responsive.manifest.json';
import {
  isTextBoxFitEnabled,
  TypeSpecimen,
  type TypeSpecimenManifest,
} from '@raynd/artx-storybook-addons';
import type { Meta, StoryObj } from '@storybook/react';
import { typographyControlsConfig } from './controls.config';

const manifest = responsiveManifest as unknown as TypeSpecimenManifest;

const meta = {
  title: 'Foundation/Responsive Typography',
  component: TypeSpecimen,
  ...typographyControlsConfig,
  parameters: {
    ...typographyControlsConfig.parameters,
    docs: {
      description: {
        component: `
Responsive typography composed from **separate DTCG token files** via a
**DTCG 2025.10 resolver** document — the standards-based alternative to
embedding responsive logic in a single token.

- **Base** (\`typography.base.json\`) defines mobile-first values.
- One **override file per viewport** (\`typography.vpm.json\`, \`typography.vpl.json\`, …)
  layers a larger \`font-size\`.
- **\`typography.resolver.json\`** declares a \`viewport\` modifier whose
  \`contexts\` compose base + overrides into per-viewport tokens.

All values are read from \`build/responsive/manifest/responsive.manifest.json\`.
Run \`artx build\` to regenerate from \`tokens/typography/\` source files.
				`,
      },
    },
  },
} satisfies Meta<typeof TypeSpecimen>;

export default meta;
type Story = StoryObj<typeof meta>;

export const ResolverSpecimen: Story = {
  name: 'Resolver Specimen',
  args: { manifest },
  render: (_, context) => (
    <TypeSpecimen
      manifest={manifest}
      showSpecValues={context.globals.typographySpec !== 'hide'}
      enableTextBoxTrim={isTextBoxFitEnabled(context.globals.typographyTextBox)}
    />
  ),
};

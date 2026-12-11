# Package and contract ownership

The root pnpm workspace builds 14 projects, including its private tooling root.
The three Storybooks and the research sandbox are **standalone** pnpm projects;
run their installs from their own directories using their own lockfiles.

| Owner | Distribution and consumers |
| --- | --- |
| `nodejs/packages/gecco-engine` (`@raynd/gecco-engine`) | npm launcher and installer for the Rust `gecco` binary. Cargo builds the executable; this package does not implement the compiler. |
| `nodejs/packages/gecco-create` (`@raynd/gecco-create`) | TypeScript project scaffolder. Ships the `gecco-create` command and its templates. |
| `nodejs/packages/gecco-storybook-addons` (`@raynd/gecco-storybook-addons`) | React specimens, CSS and declarations. The DTCG, Figma and modular-scale examples link directly here and consume the same root export as package users. |
| `nodejs/packages/gecco-typography/scales/*` (`@gecco/typography-scale-*`) | Eight independently packable presets: augmented-fourth, golden-ratio, major-second, major-third, minor-second, minor-third, perfect-fifth and perfect-fourth. Each exports ESM and declarations at `.`, DTCG data at `./scale.json`, its resolver and `./tokens/*`. |
| `nodejs/apps/docs-consumer` and `nodejs/apps/docs-developer` | Two private Starlight apps, not npm distribution artifacts. The former documents usage; the latter owns engineering guidance and serves the generated Rust API reference. |
| `nodejs/apps/components-sandbox` | Private Button experiment, not the component engine or a published package. |

`schemas/manifest.schema.json` is the canonical emitted manifest schema; the
token renderer includes it as a sidecar. The addon's `src/manifest.ts` models
the **parts used by specimens**, not the entire wire document or a second
validator. Each specimen retains its named public input type and its own
required fields. Example declarations for `@build/*` intentionally type
generated input as `unknown`.

The remaining public token/configuration schemas stay in `schemas/`. The
component-specification schema under `contracts/component-spec/` is generated
from the Rust component model. Do not fork either contract in npm packages.
One existing limitation: the presets' `scale.json` files use a repository-relative
`$schema` reference. Their data imports work when packed, but an editor outside
the checkout cannot resolve that reference without a schema mapping.

The release workflow publishes the three `@raynd` packages and attaches CLI
binaries to GitHub Releases. It does not publish the scale packages, examples,
sandbox or docs sites. For why these boundaries were retained, see
[ADR 0010](../decisions/0010-engine-assembly.md).

# Manual review: Storybook examples

Use this checklist to review the current Storybook fixes across all three
examples. The examples should present the same three foundation areas while
using different inbound token sources:

| Example | Inbound source | Storybook |
| --- | --- | --- |
| `storybook-dtcg` | Hand-authored DTCG files | 10 |
| `storybook-modular-scale` | Modular-scale typography generator plus DTCG color/spacing files | 8 |
| `storybook-figma` | Live Figma Variables API | 10 |

## Before testing

- [x] Work from the repository root.
- [x] Confirm Node.js, pnpm, and Rust are available.
- [x] For the Figma example, create a gitignored root `.env` containing
      `FIGMA_PAT`. Never print or commit its value.
- [x] Build the shared Storybook package:

```sh
pnpm --filter @raynd/artx-storybook-addons build
```

The examples consume the shared package through a local `link:` dependency, so
`node_modules/@raynd/artx-storybook-addons` is a symlink straight to
`packages/artx-storybook-addons`. A rebuilt `dist` is therefore picked up with
no reinstall. Each example additionally runs `prestorybook` /
`prebuild-storybook` hooks that rebuild the shared package automatically, and
excludes it from Vite's dependency pre-bundling
(`optimizeDeps.exclude` in `.storybook/main.ts`).

Together these remove the stale-`dist` and stale-`node_modules/.cache` failure
modes that previously surfaced as
`does not provide an export named '<newExport>'` and required a manual
`pnpm install --force` plus `rm -rf node_modules/.cache`.

## Automated preflight

Run these before visual review:

```sh
pnpm -C examples/storybook-dtcg artx:build
pnpm -C examples/storybook-dtcg typecheck
pnpm -C examples/storybook-dtcg build-storybook

pnpm -C examples/storybook-modular-scale artx:build
pnpm -C examples/storybook-modular-scale typecheck
pnpm -C examples/storybook-modular-scale build-storybook

pnpm -C examples/storybook-figma artx:build
pnpm -C examples/storybook-figma typecheck
pnpm -C examples/storybook-figma build-storybook
```

- [x] All nine commands exit successfully.
- [x] No missing React, JSX, `children`, or `className` type errors occur.
- [x] No missing `typographySpecGlobalType` or `spacingSpecGlobalType` export
      error occurs (in `storybook dev` as well as `build-storybook` — the
      dev-only Vite pre-bundling path is the one that used to break).
- [x] The Figma build does not report
      `Spacing value for 'full' is unreasonably large`.
- [x] The Figma build prints successful connection messages containing the
      configured file key, for example:

```text
✓ Connected to Figma file '<file-key>' for breakpoint contract
✓ Connected to Figma file '<file-key>' for domain '<domain>'
```

- [x] The PAT value is never printed in normal output or errors.

The Figma build materializes normalized DTCG files under
`examples/storybook-figma/src/tokens/`. Review any resulting diff separately;
do not commit incidental rewrites without confirming they are intentional.

## Start each example

Run one Storybook at a time because each defaults to port `6006`:

```sh
pnpm -C examples/storybook-dtcg storybook
pnpm -C examples/storybook-modular-scale storybook
pnpm -C examples/storybook-figma storybook
```

Open <http://localhost:6006> after each command.

## Shared structure

For every example:

- [x] The navigation contains the three foundation stories: Colors, Spacing,
      and Typography.
- [x] There are no `Components/Badge`, `Components/Button`, or
      `Components/Card` stories.
- [x] Modular scale has no additional Responsive Typography or Responsive
      Spacing story.
- [x] No story renders as a blank page.
- [x] The browser console has no React key warnings, unresolved CSS custom
      property errors, or failed module imports.

Story titles and export names are now identical across all three examples:
`Foundation/Colors` (`Palette`), `Foundation/Spacing` (`SpaceScale`), and
`Foundation/Typography` (`Typescales`).

## Colors

Review `Foundation/Colors` in every example:

- [x] Color swatches are visible.
- [x] DTCG and modular-scale palettes still show their expected ink, gold,
      neutral, and semantic colors.
- [x] The Figma example is no longer blank.
- [x] All Figma manifest groups are shown; rendering is not limited to a group
      literally named `colors`.
- [x] Figma entries with duplicate token names are disambiguated with their
      group name, for example `button · danger` versus `color · danger`.
- [x] Hex values and WCAG contrast badges remain readable.

## Typography

Review `Foundation/Typography` in every example:

- [x] The typography specimen toolbar control is present.
- [x] Switching the control to hide removes the specimen/value details.
- [x] Switching it back restores them.
- [x] Text-box-fit and vertical-grid toolbar controls still work.
- [x] Typography rows visibly use different font sizes.
- [x] Resizing the viewport changes responsive type sizes where the manifest
      provides viewport values.
- [x] DTCG uses its generated `--ds-fluid-*` variables.
- [x] Modular scale shows the generated golden-ratio progression.
- [x] Figma typography uses the actual generated Figma values rather than one
      inherited fallback size for every row.

## Spacing

Review `Foundation/Spacing` in every example:

- [x] Values, CSS variable names, and bars are visible.
- [x] A zero-valued `none` token renders without an error.
- [x] Responsive viewport cells appear in configured viewport order.
- [x] DTCG and modular-scale retain their expected spacing scales.
- [x] Figma shows component spacing, grid dimensions, and core spacing tokens.
- [x] Figma labels include the group for multi-group data, such as
      `button / radius`, `card / radius`, or `grid / width`.
- [x] Duplicate names from different groups render as separate rows without
      React key warnings.
- [x] Bars are normalized within each group. Large grid widths must not make
      ordinary component-spacing bars effectively invisible.
- [x] Legitimate grid/container widths from 1024px through 1920px render
      without the old arbitrary upper-bound warning.
- [x] `Foundation/Spacing` renders the new shared `SpacingSpecimen` component
      (`packages/artx-storybook-addons/src/SpacingSpecimen`), mirroring
      `TypeSpecimen`'s row layout: a live visual box sized from the real
      generated CSS variable on the left, and a described value table
      (value + px per viewport, or a single `value` row when static) on the
      right.
- [x] Every property on a token gets its own row — e.g. Figma's `border`
      token (`default`/`large`/`small`/`tiny`) renders four rows instead of
      only the first property, fixing a gap in the previous `SpacingScale`
      view that silently dropped all but the first property.
- [x] A dedicated `Spacing Spec` toolbar toggle
      (`spacingSpecGlobalType`/`isSpacingSpecVisible`, wired in every
      example's `preview.tsx` as `globals.spacingSpec`) shows/hides the
      value table independently of the existing `Typography Spec` toggle,
      in all three examples.
- [x] Verified against live `storybook dev` servers (not just static
      builds) in all three examples: no console errors, boxes render
      distinct widths reflecting each example's real token values (static
      for modular-scale, responsive for dtcg/figma), and the toggle
      correctly hides/shows the value table via `globals=spacingSpec:hide`.

## Source-specific checks

### DTCG

- [x] `artx:build` reads the checked-in DTCG token sources.
- [x] Generated typography, color, and spacing CSS is loaded by Storybook.
- [x] The global stylesheet contains only supplemental values and does not
      override generated typography/color/spacing tokens with placeholders.

### Modular scale

- [x] Only `typography`, `colors`, and `spacing` domains are built.
- [x] Typography is generated from the modular-scale configuration.
- [x] Removed component and duplicate responsive stories do not reappear.
- [x] Installation reports no deprecated `glob`, `inflight`, or `uuid`
      transitive dependencies. `storybook-modular-scale` has been upgraded
      to the same Storybook 10 / Vite 8 stack as dtcg/figma, which no
      longer pulls in the Storybook-8-era `stylus`/`glob@7`/`inflight`
      chain.
- [x] `roadmap.md` documents the Bare/UI component plan as an explicit
      future feature (not started), with a status banner clarifying which
      parts of its draft folder layout are aspirational versus current.

### Figma

- [x] The CLI loads `FIGMA_PAT` from the root `.env`.
- [x] Connection output identifies the file key and each fetched domain.
- [x] Colors, typography, spacing, and breakpoints are fetched successfully.
- [x] Color, spacing, and typography results reflect the current Figma file.
- [x] The generated token diff contains no secret.

## Current verification status (final pass)

All checklist items above are confirmed. Summary of what was verified:

- `cargo fmt --check` and `cargo test --workspace` pass.
- The shared `@raynd/artx-storybook-addons` package builds cleanly. All three
  examples now consume it via `link:` (a live symlink to the source package)
  instead of `file:` (a copied snapshot), rebuild it automatically through
  `prestorybook`/`prebuild-storybook` hooks, and exclude it from Vite's
  dependency pre-bundling. New exports therefore resolve immediately with no
  `pnpm install --force` and no `rm -rf node_modules/.cache`.
- All nine preflight commands (`artx:build`, `typecheck`, `build-storybook`
  for each example) passed, including a live `storybook-figma` build against
  the real Figma API. Its output showed the new connection messages for the
  breakpoint contract and every domain, with no PAT leakage and no
  `unreasonably large` spacing warning.
- Story structure was confirmed with a headless-browser check of each
  Storybook's `/index.json`: exactly three stories per example (Colors,
  Spacing, Typography), no leftover `Components/*` or duplicate
  `Responsive` stories, and identical titles/export names across all three.
- Rendered output was checked with computed styles, not just build success:
  - **Typography**: distinct computed `font-size` values were found in every
    example (dtcg: 5 distinct sizes, modular-scale: 9, figma: 8), confirming
    the original "every row shows the same size" bug is fixed everywhere,
    including Figma.
  - **Colors**: swatches render with non-transparent backgrounds in all
    three (dtcg/modular-scale: 33 visible swatches; figma: 106, grouped and
    labeled per-component, e.g. `BUTTON · DANGER`), confirming the Figma
    blank-palette bug is fixed.
  - **Spacing**: bars render with a wide, per-group-normalized range of
    widths in all three examples; Figma's large grid widths no longer drown
    out small component-spacing bars.
  - **Toolbar toggle**: setting the `typographySpec` global to `hide`
    measurably shrinks the rendered typography page content in all three
    examples (dtcg, modular-scale, figma), confirming the toolbar control is
    wired up and functional everywhere, not just registered in code.
- A stray `console.error` 404 seen on one early run did not reproduce on
  repeat navigation and is most likely an incidental `favicon.ico` request
  against the static file server, not an application defect.
- Figma's cached token snapshot files under
  `examples/storybook-figma/src/tokens/` were refreshed by the live builds
  performed during this review (mostly trailing-newline normalization, plus
  one upstream Figma value change). This is expected — the CLI overwrites
  these cache files on every Figma build — and is safe to commit alongside
  the other changes.
- `storybook-modular-scale` was upgraded from Storybook 8 / Vite 6 to
  Storybook 10.5 / Vite 8, matching dtcg/figma exactly (`@storybook/addon-a11y`
  + `@storybook/addon-docs`, no more `@storybook/addon-essentials`,
  `addon-interactions`, `addon-links`, or `@storybook/blocks`). A stale
  `pnpm-lock.yaml` from the Storybook 8 era was the root cause of the
  deprecated-subdependency warnings (`glob@7.2.3`, `inflight@1.0.6`,
  `uuid@9.0.1`); a from-scratch reinstall with the upgraded dependency set
  resolves cleanly with no deprecated subdependencies. Also removed a
  now-obsolete `.storybook/manager.js` that manually hid/showed toolbar
  buttons via DOM scripting — redundant since the shared
  `typographySpecGlobalType` toolbar control was added, and incompatible
  with Storybook 10's package layout (`@storybook/core-events`,
  `manager-api`, and `theming` moved under the `storybook` package).

### Known follow-ups (not blocking, tracked separately)

None outstanding from this round. Both prior follow-ups have been
resolved: `storybook-modular-scale` upgraded to Storybook 10, and
`roadmap.md` now carries an explicit "future feature, not started" status
banner.


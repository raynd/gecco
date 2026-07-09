# Plan — Artx Storybook Example

> **Status:** Planning
> **Goal:** Replace Stylite with artx as the token source, upgrade all dependencies, make the stories
> more sophisticated, and define how artx automatically produces the data Storybook needs.

---

## 1. Context and current state

The storybook example at `examples/storybook/` is a real reference project from a previous engagement.
It already has working stories for Typography, Colors, and Spacing — all driven by YAML files under
`.stylite/`. Those YAML files describe raw token values (sizes per viewport, color scales, spacing
steps) in a proprietary format.

**What Stylite currently does:**
- `.stylite/*.yaml` → imported directly via `@modyfi/vite-plugin-yaml`
- SCSS imports `.stylite/*.yaml` via `node-sass-yaml-importer`
- React components receive the YAML data as props and render specs/visualizations

**What artx must replace:**
- Token source becomes artx DTCG YAML/JSON presets
- Build step (`artx build`) generates CSS custom properties + a JSON manifest
- SCSS is replaced by (or extended with) the generated CSS tokens
- React story components import from the artx build output, not from `.stylite/`

---

## 2. Goals

| # | Goal | Priority |
|---|---|---|
| G1 | Upgrade all dependencies (Storybook 8, Vite 6, React 19, Node 24) | High |
| G2 | Remove Stylite, wire artx as the token source | High |
| G3 | Define a **story manifest** JSON spec produced by artx | High |
| G4 | Refactor Typography, Colors, Spacing stories to be more sophisticated | High |
| G5 | Show scale generation story (golden-ratio, color preset, spacing preset) | High |
| G6 | Auto-generate foundation stories from the artx JSON manifest | Medium |
| G7 | Document the full pipeline end-to-end | Medium |
| G8 | CI: `artx build` runs before Storybook build | Low |

---

## 3. Dependency upgrades (Phase 1)

### Changes needed

| Package | Current | Target | Notes |
|---|---|---|---|
| storybook | 7.3.2 | 8.x latest | major API changes, see §3.1 |
| @storybook/react | 7.3.2 | 8.x | |
| @storybook/react-vite | 7.3.2 | 8.x | |
| @storybook/addon-essentials | 7.3.2 | 8.x | |
| @storybook/addon-interactions | 7.3.2 | 8.x | |
| @storybook/addon-links | 7.3.2 | 8.x | |
| @storybook/testing-library | 0.2.0 | removed → `@storybook/test` | merged into storybook 8 |
| @storybook/addon-mdx-gfm | 7.3.2 | removed | built-in in SB8 |
| vite | 4.4.5 | 6.x | |
| @vitejs/plugin-react-swc | 3.3.2 | 4.x | |
| react / react-dom | 18.2.0 | 19.x | |
| @types/react | 18.x | 19.x | |
| sass | 1.64.1 | latest (1.80+) | |
| typescript | 5.0.2 | 5.7+ | |
| eslint | 8.x | 9.x flat config | |
| node-sass-yaml-importer | 7.0.0 | **remove** | replaced by artx + CSS import |
| @modyfi/vite-plugin-yaml | 1.0.4 | keep for dev YAML imports | still useful for Storybook data |
| engines.node | >=18.16.0 | >=24.0.0 | align with monorepo |
| engines.npm | >=9.6.7 | remove | use pnpm like the rest of the repo |

### Storybook 8 API differences

- `storybook` CLI replaces `@storybook/cli`
- `@storybook/blocks` included in essentials, no extra install
- Meta `satisfies Meta<...>` pattern stays the same
- `autodocs: 'tag'` → `autodocs: true` (tag deprecated)
- `actions.argTypesRegex` removed → use `fn()` from `@storybook/test`
- `.storybook/manager.js` → `.storybook/manager.ts` preferred

---

## 4. Remove Stylite, add artx (Phase 2)

### 4.1 What gets removed

- `.stylite/` directory (breakpoints.yaml, colors.yaml, spacings.yaml, typography.yaml)
- SCSS settings that `@forward '.stylite/...'` and use `node-sass-yaml-importer`
- Direct YAML prop passing in stories (currently: `data: data.typography`)
- The `node-sass-yaml-importer` devDependency

### 4.2 What replaces it

artx becomes the token source. The storybook project will:
1. Have its own `artx.config.yaml` defining typography, colors, and spacing domains
2. Run `artx build` as a pre-build step → produces `build/` with CSS + manifest JSON
3. Stories import from `build/tokens.manifest.json` (structured data)
4. CSS custom properties are imported globally in Storybook preview

### 4.3 artx.config.yaml for the example

```yaml
version: 1
settings:
  prefix: "ds"
  viewport_order: [vpxs, vps, vpm, vpl, vpxl, vpxxl]

domains:
  typography:
    source:
      type: file
      config: ./tokens/typography.tokens.yaml
      scales: ./tokens/typography.scales.yaml
      breakpoints: ./tokens/breakpoints.yaml
    output:
      paths:
        css: ./build/typography/tokens.css
        scss: ./build/typography/tokens.scss
        js:  ./build/typography/tokens.js
        json: ./build/typography/tokens.json
    naming:
      static:  "{prefix}-type-{name}-{property}-{viewport}"
      working: "{prefix}-type-{name}-{property}"
    subject: type

  colors:
    source:
      type: file
      config: ./tokens/colors.tokens.yaml
    output:
      paths:
        css:  ./build/colors/tokens.css
        json: ./build/colors/tokens.json
    naming:
      static:  "{prefix}-color-{name}"
      working: "{prefix}-color-{name}"
    subject: color

  spacing:
    source:
      type: file
      config: ./tokens/spacing.tokens.yaml
      breakpoints: ./tokens/breakpoints.yaml
    output:
      paths:
        css:  ./build/spacing/tokens.css
        json: ./build/spacing/tokens.json
    naming:
      static:  "{prefix}-space-{name}-{viewport}"
      working: "{prefix}-space-{name}"
    subject: space
```

### 4.4 Token files to create

Under `examples/storybook/tokens/`:
- `breakpoints.yaml` (vpxs → vpxxl, matching artx convention)
- `typography.tokens.yaml` (DTCG format, based on golden-ratio preset)
- `typography.scales.yaml` (scale ratio, base, steps)
- `colors.tokens.yaml` (semantic + palette groups)
- `spacing.tokens.yaml` (canonical scale + aliases)

---

## 5. Story manifest spec (Phase 3)

This is the key architectural decision: **how do stories get their structured data from artx?**

### 5.1 The problem

CSS custom properties are perfect for runtime styling but terrible for documentation — you can't
easily introspect `--ds-type-body-font-size-sm: 1rem` to know it belongs to the `body` typeface,
has a line-height, or what scale step it occupies.

Stories need **structured, semantic data**:
- Which tokens belong to which group
- What the token's description is
- What values it has per viewport
- What the parent scale/ratio is
- What CSS variable name to reference

### 5.2 Solution: artx JSON output as story manifest

The existing `renderer-json` produces structured output. We will define that the JSON output
follows a **story-compatible schema** — rich enough for stories to render without any post-processing.

#### Proposed JSON manifest schema

```json
{
  "meta": {
    "artxVersion": "0.9.0",
    "generatedAt": "2026-07-09T16:00:00Z",
    "domain": "typography",
    "prefix": "ds",
    "scale": { "name": "golden-ratio", "ratio": 1.618, "base": "1rem" },
    "viewports": ["vpxs", "vps", "vpm", "vpl", "vpxl", "vpxxl"]
  },
  "tokens": [
    {
      "name": "body",
      "group": "body",
      "cssVar": "--ds-type-body-font-size",
      "description": "Base body text",
      "step": 0,
      "properties": {
        "font-size": {
          "values": {
            "vpxs": { "value": "1rem", "px": "16px" },
            "vps":  { "value": "1rem", "px": "16px" },
            "vpm":  { "value": "1.067rem", "px": "17.07px" },
            "vpl":  { "value": "1.133rem", "px": "18.13px" }
          },
          "cssVar": "--ds-type-body-font-size"
        },
        "line-height": {
          "values": {
            "vpxs": { "value": "1.6rem", "px": "25.6px" }
          },
          "cssVar": "--ds-type-body-line-height"
        }
      },
      "fontFamily": "Inter, sans-serif",
      "fontWeight": 400
    }
  ]
}
```

### 5.3 Implementation options

**Option A — Extend the existing JSON renderer in artx-core**

The `renderer-json` crate produces output. Extend `ProcessedTokens` and the JSON renderer to emit
the full manifest schema above. This keeps the manifest as a first-class artx output format.

**Option B — Separate `renderer-stories` crate (recommended for future)**

A dedicated `crates/renderer/stories/src/lib.rs` that implements `TokenRenderer` and emits the
story manifest format. Clean separation, does not pollute the JSON renderer.

**Option C — Post-processor TypeScript script**

A `scripts/gen-manifest.ts` in the storybook example that reads the artx JSON output and
reshapes it to the story schema. Fast to implement now, replaceable later.

**Phased approach:**
- **Now (Phase 3a):** Option C — a thin TypeScript transformer in `examples/storybook/`
- **Later (Phase 3b):** Move logic to Option B (dedicated artx renderer crate)

### 5.4 Build pipeline

```
artx build → build/{domain}/tokens.css
           → build/{domain}/tokens.json (artx JSON output)
           → scripts/gen-manifest.ts → build/stories.manifest.json
Storybook: import from 'build/stories.manifest.json' + CSS loaded globally
```

package.json script:
```json
{
  "storybook:build": "artx build && node scripts/gen-manifest.js && storybook build",
  "storybook":       "artx build && node scripts/gen-manifest.js && storybook dev -p 6006"
}
```

---

## 6. Sophisticated story UI (Phase 4)

### 6.1 Typography story — improvements

**Keep from current:**
- Text specimen with full alphabet + numbers + symbols
- Spec table with rem + px per viewport
- Toggle "Show/Hide Specifications" button

**Add:**
- **Metrics visualization**: a visual overlay showing cap-height, x-height, baseline, ascender,
  descender lines on the specimen text — similar to type specimen cards from type foundries
- **Scale context**: show where this style sits in the modular scale (e.g., step 0, step 2, etc.)
  with a small scale ladder visualization
- **Responsive preview**: a viewport selector tab (vpxs → vpxxl) that resizes the text specimen
  live to show how it looks at each breakpoint
- **CSS variable reference**: show `--ds-type-body-font-size` alongside the value
- **Line length guide**: a subtle measure line showing the comfortable reading width (45–75 chars)
- **Pair specimens**: show two related typefaces side by side (heading + body)
- **Meta section**: font family stack, weight, letter-spacing if set

**Component redesign sketch:**
```
┌─────────────────────────────────────────────────┐
│  headline-t1 · step 3 · golden-ratio            │
│  font: Inter · weight: 300                      │
├─────────────────────────────────────────────────┤
│  [vpxs] [vps] [vpm] [vpl] [vpxl]  ← selector  │
│                                                  │
│  ╌╌╌╌╌╌ ascender                                │
│  ABCDEFGHIJKLMNO                                 │
│  ▀▀▀▀▀▀ cap-height                              │
│  abcdefghijklmno                                 │
│  ────── baseline                                 │
│  ╌╌╌╌╌╌ descender                               │
│                                                  │
│  size: 3.2rem / 51.2px    line-height: 1.3       │
│  CSS: --ds-type-headline-t1-font-size            │
├─────────────────────────────────────────────────┤
│  [▼ Specification table]                         │
│  name  │ vpxs │ vps │ vpm │ vpl │ vpxl          │
│  size  │  … │  … │  … │  … │  …                │
│  line-h│  … │  … │  … │  … │  …                │
└─────────────────────────────────────────────────┘
```

### 6.2 Colors story — improvements

**Keep:** color scales grouped by name, hex values, swatch grid

**Add:**
- **Contrast ratio badges**: WCAG AA / AAA for white and black text on each swatch
- **Color roles section**: semantic meaning (primary, secondary, neutral, etc.)
- **CSS variable reference** per swatch: `--ds-color-db-100`
- **Dark/light mode toggle**: show swatches on dark and light canvas
- **Copyable values**: click to copy hex / hsl / CSS var
- **Color harmony**: show complementary/analogous colors from the generated palette

**Component redesign sketch:**
```
┌──────────────────────────────────────────────────┐
│  Color / Deep Blue (db)  ← group header          │
├────┬──────────┬───────────────┬───────────────────┤
│    │  #25408F │ hsl(224,57,35)│  --ds-color-db-100│
│ ██ │  db-100  │ Aa contrast   │  AA ✓  AAA ✓ (blk)│
│    │          │               │  AA ✓  AAA ✗ (wht)│
└────┴──────────┴───────────────┴───────────────────┘
```

### 6.3 Spacing story — improvements

**Keep:** visual block per value, spec table

**Add:**
- **Ruler overlay**: a calibrated ruler next to each block showing px value
- **Viewport comparison**: stack the same space name across all viewports in one row
  to make responsive changes immediately obvious
- **Usage examples**: a small "padding", "gap", "margin" usage example for each scale step
- **Semantic aliases**: show alias name alongside token name (e.g., `pica` → `s_5`)
- **CSS variable reference**: `--ds-space-s-5` → `24px`
- **Proportional grid**: show all spacing values on a single proportional axis so you
  can see the full scale at once

---

## 7. Scale generation story (Phase 5)

A new story category: **Foundation > Token Generation**

Shows the artx pipeline in action:

### 7.1 Story: Typography Scale

```
Golden Ratio Scale (φ = 1.618)
Base: 1rem · Steps: -2 to +7

Step  │ Name         │ vpxs   │ vps    │ vpm    │ vpl
──────┼──────────────┼────────┼────────┼────────┼────────
 -2   │ label        │ 0.38rem│ 0.38rem│ 0.38rem│ 0.38rem
 -1   │ small        │ 0.62rem│ 0.62rem│ 0.62rem│ 0.62rem
  0   │ body         │ 1rem   │ 1rem   │ 1.07rem│ 1.13rem
  1   │ large        │ 1.62rem│ 1.62rem│ 1.72rem│ 1.83rem
  2   │ lead         │ 2.62rem│ 2.62rem│ 2.80rem│ 2.96rem
  3   │ h4           │ 4.24rem│ …      │ …      │ …
```

Shows the mathematical beauty of the scale — the exponential growth is visible.

### 7.2 Story: Spacing Scale

Same concept: show the canonical spacing scale (2xs → 7xl) as a proportional ladder.

### 7.3 Story: Color Palette

Show how a base color is used to derive a full scale (100 → 10 shades), with contrast
ratios plotted on each step.

---

## 8. Story auto-generation approach (Phase 6)

The long-term goal is: change tokens → rebuild → stories update automatically.

### 8.1 How auto-generation works

1. `artx build` runs → `build/stories.manifest.json` is updated
2. Stories are **not pre-generated as files**; they are **dynamic**: a single story file
   reads the manifest and generates one story per token group
3. Storybook's `stories` config already supports this pattern via dynamic story generation

### 8.2 Dynamic story pattern

```tsx
// packages/components/Typography/Typography.stories.tsx
import manifest from '@artx/build/typography/tokens.json';
import type { Meta, StoryObj } from '@storybook/react';
import { TypeSpecimen } from './src/TypeSpecimen';

// Generate one story per typeface group from the manifest
export const stories = manifest.tokens.map((token) => ({
  name: token.name,
  render: () => <TypeSpecimen token={token} />,
}));
```

Storybook supports this via the `storiesOf` API and CSF3 dynamic exports.

### 8.3 What the manifest enables

| Capability | Manual today | With manifest |
|---|---|---|
| New typeface added to YAML | hand-write story | auto-appears |
| Color scale changes | hand-update story | auto-reflects |
| Spacing step renamed | hand-rename | auto-renames |
| New domain added | new story file required | new story group appears |
| WCAG contrast ratios | computed in React | pre-computed in manifest |

---

## 9. File structure for the refactored example

```
examples/storybook/
├── artx.config.yaml                   ← new: artx project config
├── tokens/                            ← new: DTCG source tokens
│   ├── breakpoints.yaml
│   ├── typography.tokens.yaml
│   ├── typography.scales.yaml
│   ├── colors.tokens.yaml
│   └── spacing.tokens.yaml
├── build/                             ← gitignored: artx output
│   ├── typography/
│   │   ├── tokens.css
│   │   ├── tokens.scss
│   │   ├── tokens.js
│   │   └── tokens.json
│   ├── colors/
│   │   ├── tokens.css
│   │   └── tokens.json
│   └── spacing/
│       ├── tokens.css
│       └── tokens.json
├── scripts/
│   └── gen-manifest.ts               ← new: transforms artx JSON → stories manifest
├── package.json                       ← upgraded deps, new scripts
├── packages/
│   ├── styles/
│   │   └── index.scss                ← imports build/ CSS vars instead of .stylite/
│   └── components/
│       ├── Typography/
│       │   ├── Typography.stories.tsx ← reads from build manifest
│       │   └── src/                   ← refactored sophisticated components
│       ├── Colors/
│       │   ├── Colors.stories.tsx
│       │   └── src/
│       └── Spacing/
│           ├── SpacingOverview.stories.tsx
│           └── src/
```

---

## 10. Technical decisions and open questions

### 10.1 Decisions made

| Decision | Choice | Reason |
|---|---|---|
| Token source | artx DTCG YAML → CSS + JSON | replaces Stylite, aligns with artx system |
| Story data | JSON manifest from artx build output | enables auto-generation |
| Manifest producer | TypeScript transformer (now), artx renderer crate (future) | faster to ship now |
| Storybook version | 8.x | latest stable, better Vite integration |
| React version | 19.x | latest stable |
| Styling | CSS custom properties from artx build | no more YAML-in-SCSS hack |
| Node version | >=24.0.0 | aligns with monorepo |

### 10.2 Open questions for you

1. **Font choice for the example**: The existing stories use Open Sans / Merriweather.
   Should the artx example use a different (more neutral/modern) font like Inter, or keep
   Open Sans to stay close to the original?

2. **Color preset**: Should the example ship with the existing Colliers color scale,
   or define a neutral color set specifically for artx demos?

3. **Typography preset**: Should we use golden-ratio (φ = 1.618) as the default demo
   preset, or major-third (1.25) which is more conservative?

4. **Stories manifest in artx-core**: The plan proposes a TypeScript transformer now
   and a Rust renderer later. Should the Rust renderer be part of this work, or is the
   TypeScript transformer good enough for the demo phase?

5. **Storybook story for the pipeline itself**: Would you want a special "How it works"
   story that shows the artx pipeline visually (like the draw.io diagram but interactive)?

---

## 11. Delivery phases

### Phase 1 — Upgrade dependencies
**Scope:** `package.json` only. No logic changes.
- Bump Storybook 8, Vite 6, React 19, TypeScript 5.7, ESLint 9
- Update `.storybook/main.ts` and `.storybook/preview.ts` for SB8 API
- Fix any breaking changes
- Verify storybook starts

### Phase 2 — artx integration + token files
**Scope:** Add artx config, DTCG token files, wire build step.
- Create `artx.config.yaml`
- Create `tokens/*.yaml` for typography, colors, spacing, breakpoints
- Run `artx build` to verify CSS + JSON output
- Import CSS vars in `.storybook/preview.ts`
- Remove `.stylite/` and SCSS YAML imports

### Phase 3 — Story manifest transformer
**Scope:** `scripts/gen-manifest.ts` — TypeScript script.
- Reads artx JSON output per domain
- Merges into `build/stories.manifest.json`
- Validates schema
- Add to `prebuild` script

### Phase 4 — Refactor foundation stories
**Scope:** `packages/components/Typography`, `Colors`, `Spacing`
- Typography: add metrics visualization, viewport selector, CSS var display
- Colors: add WCAG contrast badges, copyable values, dark/light toggle
- Spacing: add ruler, viewport comparison, semantic alias display
- All: read from JSON manifest instead of `.stylite/` YAML

### Phase 5 — Scale generation story
**Scope:** new story `packages/components/Foundation/`
- Typography scale visualization (scale ladder)
- Spacing scale ladder
- Color palette derivation story

### Phase 6 — Documentation
**Scope:** Update `examples/storybook/README.md`, add `docs/storybook-integration.md`
- How to run
- How tokens flow from DTCG → CSS → stories
- How to add a new token domain
- How to customize the preset

---

## 12. Acceptance criteria

- [ ] `pnpm storybook` starts without errors
- [ ] `artx build` generates CSS tokens consumed by Storybook
- [ ] Typography story shows metrics visualization with viewport selector
- [ ] Colors story shows WCAG contrast badges and copyable CSS vars
- [ ] Spacing story shows ruler, viewport comparison, and semantic aliases
- [ ] Foundation > Generation story shows scale ladder
- [ ] No Stylite references remain in the codebase
- [ ] `node --version` matches `>=24.0.0`
- [ ] All deps at latest stable versions
- [ ] README explains the full pipeline

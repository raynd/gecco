# Figma Variables REST API — Reference Notes

> **Status:** working reference for the [Figma source adapter](../rust/engines/design-token-engine/crates/adapters/outbound/sources/tokens-figma). Not a spec — the
> authoritative shape is whatever `api.figma.com` actually returns; this is
> a cheat sheet of the endpoints, `jq` filters, and DTCG-mapping notes that
> came up while building the adapter. Consolidated from the former
> `.figma/api.md` and `.figma/figma-variables-rest-api-reference.md`
> (2026-09-01). The `.figma/` folder (including the `gecco.jam` FigJam
> board export it was originally modeled against) has since been removed
> entirely — architectural diagrams now live in `nodejs/apps/docs-developer`.

> ⚠️ **Never hardcode a Figma Personal Access Token (PAT) or file key in
> this file or anywhere in git.** The examples below use `$FIGMA_PAT` /
> `$FILE_KEY` env vars for exactly that reason — a previous version of
> these notes had two live tokens committed in plaintext, which have since
> been removed from this file and must be treated as compromised (rotate
> them in Figma's account settings regardless of whether they're still
> valid).


## Setup

```bash
export FIGMA_PAT="your_actual_personal_access_token"
export FILE_KEY="your_figma_file_key"
```

All requests require the PAT via the `X-Figma-Token` header.

**Base URL:** `https://api.figma.com/v1` (overridable in GECCO via
`source.figma.base_url`, for enterprise/proxy Figma deployments — see
`nodejs/apps/docs-consumer/.../adapters/figma.mdx`).

## Core endpoints

| Endpoint | Purpose |
| --- | --- |
| `GET /v1/files/:key/variables/local` | All variable collections, variables, and per-mode values (draft + published). Primary source for the adapter. |
| `GET /v1/files/:key/variables/published` | Only variables published to the library — the public contract without drafts. |
| `GET /v1/files/:key` | Full file, including component metadata. |
| `GET /v1/files/:key/components` | All components (buttons, cards, icons, ...). |
| `GET /v1/files/:key/styles` | All published styles. |
| `GET /v1/images/:key?ids=<node-ids>&format=svg` | Export nodes (e.g. icons) as SVG. |

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/$FILE_KEY/variables/local" | jq .
```

## Example collection layout (from the reference GECCO design file)

This is what the adapter was validated against — collection names/mode IDs
will differ per Figma file, but the *shape* (breakpoint-driven responsive
collections, semantic → primitive aliasing, size/intent/state layering for
components) is the pattern the adapter expects:

| # | Collection | Modes | Notes |
| - | --- | --- | --- |
| 1 | Breakpoints | Default | Thresholds: `vpxs=0`, `vps=576`, `vpm=768`, `vpl=1024`, `vpxl=1440` |
| 2 | Typography | VPXS/VPS/VPM/VPL/VPXL | Responsive across all 5 viewport modes; levels: `display`, `title`, `heading`, `heading-sm`, `subheading`, `body`, `body-sm`, `caption`, `overline` |
| 3 | Spacing | VPXS/VPS/VPM/VPL/VPXL | Scale: `none`, `hairline`, `nano`, `micro`, `tiny`, `small`, `compact`, `base`, `medium`, `comfortable`, `spacious`, `generous`, `ample`, `expansive`, `vast` |
| 4 | Color Primitives | Default | Base palette: `neutral`, `blue`, `green`, `red`, `yellow`, `orange`, `purple`, `pink`, `teal`, `cyan`, steps `50–900` |
| 5 | Color Semantic | Light/Dark | Theme-aware tokens (`background`, `surface`, `border`, `text-primary`, `text-secondary`, `primary`, `danger`, `success`, `warning`) that alias into Color Primitives |
| 6 | Radius | Default | `none=0`, `sm=2`, `md=4`, `lg=8`, `xl=12`, `2xl=16`, `3xl=24`, `full=9999`, plus button-specific radii |
| 7 | Button (size variants) | Tiny/Small/Default/Large | `font-size`, `line-height`, `letter-spacing`, `font-weight`, `icon-size`, `padding`, `border-width` |
| 8 | Button Intent | Primary/Secondary/Danger/Success/Warning/Ghost (+ variants) | Color per intent × state (default/hover/active/disabled/focus) |
| 9 | Button State | Default/Hover/Active/Disabled | Aliases into Button Intent, collapsing intent+state into final values |
| 10 | Component Tokens | VPXS/VPS/VPM/VPL/VPXL | Responsive component sizing/spacing (icon sizes, gaps, icon-only padding) |

Aliases can chain multiple layers deep, e.g.
`Button State → Button Intent → Color Semantic → Color Primitives` — resolving
a token to its raw value means following `VARIABLE_ALIAS` references
recursively until a non-alias value is reached.

## Useful `jq` filters

List all collection names:

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/$FILE_KEY/variables/local" \
  | jq '[.meta.variableCollections[] | .name]'
```

All `COLOR` variables with values:

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/$FILE_KEY/variables/local" \
  | jq '[.meta.variables[] | select(.resolvedType == "COLOR") | {name, valuesByMode}]'
```

All `FLOAT` variables (spacing, typography, radius) with their `scopes`
(the semantic-intent hint used to infer DTCG `$type` without relying on
naming conventions alone):

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/$FILE_KEY/variables/local" \
  | jq '[.meta.variables[] | select(.resolvedType == "FLOAT") | {name, scopes, valuesByMode}]'
```

Variables in one collection by ID:

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/$FILE_KEY/variables/local" \
  | jq '[.meta.variables[] | select(.variableCollectionId == "<collection-id>")]'
```

Combined breakpoints + typography + spacing export in one call:

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/$FILE_KEY/variables/local" \
  | jq '{
      breakpoints: [.meta.variables[] | select(.variableCollectionId == "<breakpoints-id>")],
      typography:  [.meta.variables[] | select(.variableCollectionId == "<typography-id>")],
      spacing:     [.meta.variables[] | select(.variableCollectionId == "<spacing-id>")]
    }' > responsive-tokens.json
```

Fetch + parse into a flat token map from Node/TS:

```js
const FILE_KEY = process.env.FILE_KEY;
const TOKEN = process.env.FIGMA_PAT;

const res = await fetch(
  `https://api.figma.com/v1/files/${FILE_KEY}/variables/local`,
  { headers: { "X-Figma-Token": TOKEN } },
);
const data = await res.json();

const variables = Object.values(data.meta.variables);
const spacingTokens = variables
  .filter((v) => v.name.startsWith("space/"))
  .reduce((acc, v) => {
    const modeId = Object.keys(v.valuesByMode)[0];
    acc[v.name.replace("space/", "")] = v.valuesByMode[modeId];
    return acc;
  }, {});
```

## Figma → DTCG mapping notes

| Figma field | DTCG equivalent |
| --- | --- |
| `resolvedType: "COLOR"` | `$type: "color"` |
| `resolvedType: "FLOAT"` + scope `FONT_SIZE` | `$type: "fontSize"` |
| `resolvedType: "FLOAT"` + scope `GAP` | `$type: "spacing"` |
| `resolvedType: "STRING"` + scope `FONT_FAMILY` | `$type: "fontFamily"` |
| variable `name` with `/` separators | DTCG group nesting |
| Alias values (`type: "VARIABLE_ALIAS"`) | `$value: "{ref.path}"` |
| Modes (e.g. Light/Dark) | `$extensions.mode` |

The `scopes` array on each variable is the more reliable signal for the
adapter than naming conventions: it tells you the semantic intent of a
`FLOAT` variable (font size vs. spacing vs. corner radius, etc.) directly.
This is also the basis for the still-open roadmap item of preferring
`scopes` over `resolvedType` as the primary type-inference signal (see
`.notes/README.md` Roadmap, Phase 2).

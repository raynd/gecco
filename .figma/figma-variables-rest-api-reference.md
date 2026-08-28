# Figma Variables REST API Reference

**File key:** `mKha9WPkMOTMdTieDrhLIL`  
**Base URL:** `https://api.figma.com/v1`

All requests require a personal access token via the `X-Figma-Token` header.

## Set Environment Variable

To use the `FIGMA_PAT` environment variable, set the FIGMA_PAT in your terminal

```bash
export FIGMA_PAT="your_actual_personal_access_token"
```

## Formatted output

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" | jq .
```

## 1. Get All Local Variables

Returns every variable collection, variable, and their values across all modes. The response contains `meta.variableCollections` (collections with modes) and `meta.variables` (all variables with `resolvedType` and `valuesByMode`).

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local"
```

## 2. Get Published Variables

Returns only variables published to the library. Useful for design system consumers who need the public contract without internal or draft tokens.

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/published"
```

## 3. Breakpoints

Breakpoint thresholds defining the responsive tiers used by Typography and Spacing.

**Thresholds:** `vpxs=0`, `vps=576`, `vpm=768`, `vpl=1024`, `vpxl=1440`

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables[] | select(.variableCollectionId == "VariableCollectionId:15:3")]'
```

**Collection:** `VariableCollectionId:15:3`  
**Modes:** Default  
**Variables:** 5

## 4. Typography (Responsive)

Font size, line height, and letter spacing per type scale level. Typography is responsive across five viewport modes.

**Levels:** `display`, `title`, `heading`, `heading-sm`, `subheading`, `body`, `body-sm`, `caption`, `overline`

**Mode IDs:** `15:6=VPXS`, `15:7=VPS`, `15:8=VPM`, `15:9=VPL`, `15:10=VPXL`

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables[] | select(.variableCollectionId == "VariableCollectionId:15:9")]'
```

**Collection:** `VariableCollectionId:15:9`  
**Modes:** VPXS, VPS, VPM, VPL, VPXL  
**Variables:** 47

## 5. Spacing (Responsive)

Spacing tokens scale across the same five viewport modes as Typography.

**Scale:** `none`, `hairline`, `nano`, `micro`, `tiny`, `small`, `compact`, `base`, `medium`, `comfortable`, `spacious`, `generous`, `ample`, `expansive`, `vast`

**Mode IDs:** `15:11=VPXS`, `15:12=VPS`, `15:13=VPM`, `15:14=VPL`, `15:15=VPXL`

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables[] | select(.variableCollectionId == "VariableCollectionId:15:42")]'
```

**Collection:** `VariableCollectionId:15:42`  
**Modes:** VPXS, VPS, VPM, VPL, VPXL  
**Variables:** 49

## 6. Color Primitives

Base color palette with raw values.

**Scales:** `neutral`, `blue`, `green`, `red`, `yellow`, `orange`, `purple`, `pink`, `teal`, `cyan` with steps `50-900`

**Mode:** Default

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables[] | select(.variableCollectionId == "VariableCollectionId:3:2")]'
```

**Collection:** `VariableCollectionId:3:2`  
**Modes:** Default  
**Variables:** 90

## 7. Color Semantic

Theme-aware semantic tokens that alias into Color Primitives. Supports Light and Dark modes.

**Tokens:** `background`, `surface`, `border`, `text-primary`, `text-secondary`, `primary`, `danger`, `success`, `warning`

Values are `VARIABLE_ALIAS` references.

**Mode IDs:** `3:1=Light`, `3:2=Dark`

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables[] | select(.variableCollectionId == "VariableCollectionId:3:60")]'
```

**Collection:** `VariableCollectionId:3:60`  
**Modes:** Light, Dark  
**Variables:** 93

## 8. Radius

Border radius tokens.

**Values:** `none=0`, `sm=2`, `md=4`, `lg=8`, `xl=12`, `2xl=16`, `3xl=24`, `full=9999`, `button-rounded=6`, `button-pill=9999`

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables[] | select(.variableCollectionId == "VariableCollectionId:3:100")]'
```

**Collection:** `VariableCollectionId:3:100`  
**Modes:** Default  
**Variables:** 11

## 9. Button (Size Variants)

Button layout and typography tokens per size.

**Tokens:** `font-size`, `line-height`, `letter-spacing`, `font-weight`, `icon-size`, `padding`, `border-width`

**Mode IDs:** `28:0=Tiny`, `28:1=Small`, `28:2=Default`, `28:3=Large`

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables[] | select(.variableCollectionId == "VariableCollectionId:28:2")]'
```

**Collection:** `VariableCollectionId:28:2`  
**Modes:** Tiny, Small, Default, Large  
**Variables:** 25

## 10. Button Intent (Color by Purpose)

Button color tokens per intent, covering background, foreground, and border for default, hover, active, disabled, and focus states.

**Mode IDs:** `115:0=Primary`, `115:1=Secondary`, `115:2=Danger`, `115:3=Success`, `115:4=Warning`, `115:5=Ghost`, plus ghost variants.

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables[] | select(.variableCollectionId == "VariableCollectionId:115:109")]'
```

**Collection:** `VariableCollectionId:115:109`  
**Modes:** 11 intents  
**Variables:** 18

## 11. Button State

State-resolved tokens aliasing into Button Intent. These collapse intent and state into final values.

**Mode IDs:** `127:4=Default`, `127:5=Hover`, `127:6=Active`, `127:7=Disabled`

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables[] | select(.variableCollectionId == "VariableCollectionId:127:7")]'
```

**Collection:** `VariableCollectionId:127:7`  
**Modes:** Default, Hover, Active, Disabled  
**Variables:** 3

## 12. Component Tokens (Responsive)

Component-level sizing and spacing tokens across five viewport modes. Includes button icon sizes, gaps, and icon-only padding.

**Mode IDs:** `34:0=VPXS`, `34:1=VPS`, `34:2=VPM`, `34:3=VPL`, `34:4=VPXL`

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables[] | select(.variableCollectionId == "VariableCollectionId:34:2")]'
```

**Collection:** `VariableCollectionId:34:2`  
**Modes:** VPXS, VPS, VPM, VPL, VPXL  
**Variables:** 18

# Utility: Combined Responsive Config

Fetch breakpoints, typography, and spacing in one call and save the result to a single JSON file.

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '{
      breakpoints: [.meta.variables[] | select(.variableCollectionId == "VariableCollectionId:15:3")],
      typography: [.meta.variables[] | select(.variableCollectionId == "VariableCollectionId:15:9")],
      spacing: [.meta.variables[] | select(.variableCollectionId == "VariableCollectionId:15:42")]
    }' > responsive-tokens.json
```

# Resolving Variable Aliases

Many semantic and component tokens use `VARIABLE_ALIAS` references instead of raw values.

To resolve an alias:

1. Read the referenced variable ID from the alias value.
2. Look up that ID in the `meta.variables` map returned by the Variables API.
3. If the referenced variable is itself a `VARIABLE_ALIAS`, repeat the lookup.
4. Continue recursively until a raw value is reached.

Aliases can chain through multiple token layers. For example:

`Button State → Button Intent → Color Semantic → Color Primitives`

This recursive resolution is required when consuming semantic or component tokens that do not contain raw values directly.

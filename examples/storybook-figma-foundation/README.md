# storybook-figma-foundation — Full design-system foundation from Figma

This example demonstrates the **Figma foundation adapter**: all four foundation
domains are sourced live from Figma variables. Nothing is read from local
token files — the adapter is the single source of truth for the entire
design-system foundation.

> **Note:** this example currently uses the mode-fan-out responsive model. The
> active refactor ([`.prompt/plans/figma-dtcg-normalization.md`](../../.prompt/plans/figma-dtcg-normalization.md))
> will migrate it to the DTCG resolver flow so `figma` and `file` sources
> resolve breakpoints identically.

| Domain      | Figma collection | Responsive                                 |
| ----------- | ---------------- | ------------------------------------------ |
| Colors      | Color Semantic   | No (light/dark modes)                      |
| Typography  | Typography       | Yes (VPS/VPM/VPL/VPXL modes → breakpoints) |
| Spacing     | Spacing          | Yes (VPS/VPM/VPL/VPXL modes → breakpoints) |
| Breakpoints | Breakpoints      | No (single-mode dimension values)          |

## How responsive tokens work

The Figma adapter implements the same responsive model as the DTCG file-based
resolver path (`examples/storybook-figma`). Instead of a `typography.resolver.json`
composing separate files, the adapter fans out **one `ResolvedToken` per mode**
from the Figma collection's modes, each tagged with `scope = <canonical_label>`.

The render pipeline maps `scope = "vpm"` → `RenderScope::Responsive { viewport: "vpm" }`,
producing identical CSS custom properties and `@media` queries to the file-based path.

## Prerequisites

A Figma **Personal Access Token (PAT)** with access to `mKha9WPkMOTMdTieDrhLIL`:

```bash
export FIGMA_PAT="figd_..."
```

## Usage

```bash
pnpm install
export FIGMA_PAT="figd_..."

# Build all domains from Figma
pnpm artx:build

# Build individual domains
pnpm artx:build:colors
pnpm artx:build:typography
pnpm artx:build:spacing
pnpm artx:build:breakpoints

# Validate config + connectivity without writing output
../../packages/artx-cli/target/release/artx validate

# Run Storybook
pnpm storybook
```

## Config summary

### Colors (static, light/dark)

```yaml
colors:
  source:
    type: figma
    figma:
      collection: "Color Semantic"
      mode_map: { "Light": "light", "Dark": "dark" }
      mode: light
```

### Typography (responsive, modes = breakpoints)

```yaml
typography:
  source:
    type: figma
    figma:
      collection: "Typography"
      types:
        - scope: "FONT_SIZE"
          domain_type: "fontSize"
        - scope: "FONT_FAMILY"
          domain_type: "fontFamily"
      breakpoints_from: "Breakpoints"
      mode_map:
        "VPS": "vps"
        "VPM": "vpm"
        "VPL": "vpl"
        "VPXL": "vpxl"
```

The `breakpoints_from` field activates the responsive fan-out. The `types`
array restricts which Figma variable scopes are emitted — variables not
matching any listed `scope` are silently skipped, keeping the output clean.

### Spacing (responsive, same pattern as typography)

```yaml
spacing:
  source:
    type: figma
    figma:
      collection: "Spacing"
      types:
        - scope: "GAP"
          domain_type: "spacing"
      breakpoints_from: "Breakpoints"
      mode_map: { "VPS": "vps", ... }
```

### Breakpoints (static dimension values)

```yaml
breakpoints:
  source:
    type: figma
    figma:
      collection: "Breakpoints"
      types:
        - scope: "WIDTH"
          domain_type: "viewport"
```

## Troubleshooting

- PAT errors: confirm `FIGMA_PAT` is exported and the token has read access.
- `collection not found`: check exact Figma collection name; fuzzy matching
  (case-insensitive, symbols stripped) is applied but the name must broadly match.
- No responsive tokens generated: verify the collection has more than one mode;
  single-mode collections are treated as static.
- Wrong breakpoint labels: ensure `mode_map` covers all Figma mode names in
  the collection (unmapped names fall back to kebab-cased raw names).

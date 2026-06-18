---
title: Breakpoints
description: Viewport breakpoints for responsive design.
---

Breakpoints define the viewport widths where your design adapts. Nova keeps breakpoints in a separate foundation package so they can be shared across typography, spacing, and other domains.

## Breakpoint Definitions

```yaml
# packages/foundation/breakpoints/src/breakpoints.yaml

$schema: "https://www.designtokens.org/schemas/2025.10/format.json"
$type: dimension
$description: "Responsive breakpoint tokens for media queries"

breakpoint:
  vps:
    $type: dimension
    $value: "576px"
    $description: "Mobile — phone landscape"
  vpm:
    $type: dimension
    $value: "768px"
    $description: "Tablet — portrait"
  vpl:
    $type: dimension
    $value: "992px"
    $description: "Laptop — small desktops"
  vpxl:
    $type: dimension
    $value: "1200px"
    $description: "Desktop — standard monitors"
  vpxxl:
    $type: dimension
    $value: "1920px"
    $description: "Large desktop — Full HD and above"
```

## Viewport Naming

The default naming follows the `vp` (viewport) prefix convention:

| Token | Width | Description |
|-------|-------|-------------|
| `vps` | 576px | Small — phone landscape |
| `vpm` | 768px | Medium — tablet portrait |
| `vpl` | 992px | Large — laptop |
| `vpxl` | 1200px | Extra large — desktop |
| `vpxxl` | 1920px | Extra extra large — large desktop |

## Customization

Breakpoint naming is **project-agnostic**. You can use any convention:

```yaml
# Alternative: T-shirt sizes
breakpoint:
  xs:
    $value: "375px"
  sm:
    $value: "576px"
  md:
    $value: "768px"
  lg:
    $value: "992px"
  xl:
    $value: "1200px"
```

```yaml
# Alternative: Device-based
breakpoint:
  phone:
    $value: "375px"
  tablet:
    $value: "768px"
  laptop:
    $value: "1024px"
  desktop:
    $value: "1440px"
```

The CLI reads breakpoint names dynamically from the YAML — no hardcoded values.

## Mobile-First Cascade

Nova uses a **mobile-first** approach. Styles are defined for the smallest viewport, then progressively enhanced:

```css
/* Base styles (mobile) */
:root {
  --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vps);
}

/* Tablet and up */
@media (min-width: 768px) {
  :root {
    --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vpm);
  }
}

/* Desktop and up */
@media (min-width: 1200px) {
  :root {
    --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vpxl);
  }
}
```

## Usage with Typography

Typography tokens reference breakpoints for responsive values:

```yaml
typography:
  body-copy:
    $extensions:
      ds:
        responsive:
          vps: 1        # 1× at mobile
          vpm: 1.067    # 1.067× at tablet
          vpxxl: 1.133  # 1.133× at large desktop
        lineHeight:
          vps: 1.5      # Line height at mobile
```

Missing viewports **inherit from the previous** (mobile-first cascade):
- If `vpl` is missing, it uses `vpm`
- If `vpm` is missing, it uses `vps`

## Configuration

Point the CLI to your breakpoints file:

```yaml
# nova.config.yaml
typo:
  breakpoints: ../foundation/breakpoints/src/breakpoints.yaml
```

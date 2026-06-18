---
title: Colors
description: Color token system (planned).
---

:::caution[Coming Soon]
The colors domain is planned but not yet implemented.
:::

## Planned Features

- **Primitives** — Base color palette (hue, saturation, lightness)
- **Semantic** — Named colors with meaning (success, warning, error)
- **Themes** — Light/dark mode variants
- **Contrast** — WCAG accessibility calculations

## Future YAML Format

```yaml
$schema: "https://www.designtokens.org/schemas/2025.10/format.json"
$type: color

color:
  primitive:
    blue:
      50:
        $type: color
        $value: "#eff6ff"
      500:
        $type: color
        $value: "#3b82f6"
      900:
        $type: color
        $value: "#1e3a8a"

  semantic:
    primary:
      $type: color
      $value: "{color.primitive.blue.500}"
    
    success:
      $type: color
      $value: "#22c55e"
    
    error:
      $type: color
      $value: "#ef4444"
```

## Future CLI Commands

```sh
nova colors validate
nova colors build --format css
nova colors build --format scss
nova colors build --format js
nova colors build --format json
```

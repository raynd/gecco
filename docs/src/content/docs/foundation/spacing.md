---
title: Spacing
description: Spacing token system (planned).
---

:::caution[Coming Soon]
The spacing domain is planned but not yet implemented.
:::

## Planned Features

- **Scale** — Spacing scale based on baseline unit
- **Rhythm** — Vertical rhythm for typography alignment
- **Insets** — Padding presets (squish, stretch, square)
- **Stack/Inline** — Component spacing tokens

## Future YAML Format

```yaml
$schema: "https://www.designtokens.org/schemas/2025.10/format.json"
$type: dimension

spacing:
  $extensions:
    ds:
      base: 4px        # 4px baseline grid
      scale: [0, 0.5, 1, 1.5, 2, 3, 4, 6, 8, 12, 16, 24, 32]

  0:
    $type: dimension
    $value: "0"
  
  1:
    $type: dimension
    $value: "4px"
  
  2:
    $type: dimension
    $value: "8px"
  
  4:
    $type: dimension
    $value: "16px"
  
  8:
    $type: dimension
    $value: "32px"

inset:
  default:
    $type: dimension
    $value: "{spacing.4}"
  
  squish:
    $extensions:
      ds:
        horizontal: "{spacing.4}"
        vertical: "{spacing.2}"
  
  stretch:
    $extensions:
      ds:
        horizontal: "{spacing.2}"
        vertical: "{spacing.4}"
```

## Future CLI Commands

```sh
artx spacing validate
artx spacing build --format css
artx spacing build --format scss
artx spacing build --format js
artx spacing build --format json
```

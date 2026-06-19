---
title: YAML Format Reference
description: Complete DTCG YAML format for typography tokens.
---

Artx uses DTCG-compliant YAML with vendor extensions for computation.

## Full Example

```yaml
# packages/foundation/typography/src/typography.yaml

$schema: "https://www.designtokens.org/schemas/2025.10/format.json"
$type: typography
$description: "Typography design tokens with scale + responsive multipliers"

# Font family tokens
font:
  family:
    sans:
      $type: fontFamily
      $value: ["Inter", "ui-sans-serif", "system-ui", "-apple-system", "sans-serif"]
      $description: "Primary sans-serif font stack"

    mono:
      $type: fontFamily
      $value: ["JetBrains Mono", "ui-monospace", "Fira Code", "monospace"]
      $description: "Monospace font for code"

# Typography system
typography:
  $type: typography
  $description: "Typography system with modular scale and responsive multipliers"

  # Computation configuration (vendor extension)
  $extensions:
    ds:
      scale: major-third    # 1.250 — defines relationship between type sizes
      base:
        fontSize: 1.5rem    # step 0 base (mobile-first)

  # Token definitions
  body-copy:
    $type: typography
    $description: "Standard body text — baseline (step 0)"
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 400
      letterSpacing: "0"
    $extensions:
      ds:
        group: body
        step: 0
        responsive:
          vps: 1
          vpm: 1.067
          vpxxl: 1.133
        lineHeight:
          vps: 1.5
          vpxxl: 1.5

  atlas:
    $type: typography
    $description: "Display heading — extra large"
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 800
      letterSpacing: "-0.03em"
    $extensions:
      ds:
        group: display
        step: 6
        responsive:
          vps: 1
          vpm: 1.3
          vpl: 1.6
          vpxl: 2.0
          vpxxl: 2.4
        lineHeight:
          vps: 1.1
          vpxxl: 1.0
```

## Structure

### Root Level

| Field | Required | Description |
|-------|----------|-------------|
| `$schema` | Yes | DTCG schema URL |
| `$type` | Yes | Root type (`typography`) |
| `$description` | No | Human-readable description |

### Font Families

```yaml
font:
  family:
    sans:
      $type: fontFamily
      $value: ["Inter", "sans-serif"]
      $description: "Primary font stack"
```

| Field | Required | Description |
|-------|----------|-------------|
| `$type` | Yes | Must be `fontFamily` |
| `$value` | Yes | Array of font names (fallback order) |
| `$description` | No | Documentation |

### Typography Group

```yaml
typography:
  $type: typography
  $extensions:
    ds:
      scale: major-third
      base:
        fontSize: 1.5rem
```

| Field | Required | Description |
|-------|----------|-------------|
| `$type` | Yes | Must be `typography` |
| `$extensions.ds.scale` | Yes | Modular scale name or ratio |
| `$extensions.ds.base.fontSize` | Yes | Base font size (step 0) |

### Token Definition

```yaml
body-copy:
  $type: typography
  $description: "Standard body text"
  $value:
    fontFamily: "{font.family.sans}"
    fontWeight: 400
    letterSpacing: "0"
  $extensions:
    ds:
      group: body
      step: 0
      responsive:
        vps: 1
        vpxxl: 1.133
      lineHeight:
        vps: 1.5
```

| Field | Required | Description |
|-------|----------|-------------|
| `$type` | Yes | Must be `typography` |
| `$description` | No | Token documentation |
| `$value.fontFamily` | Yes | Font family (can be reference) |
| `$value.fontWeight` | Yes | Font weight (100–900) |
| `$value.letterSpacing` | No | Letter spacing |
| `$extensions.ds.group` | Yes | Semantic group |
| `$extensions.ds.step` | Yes | Position in scale |
| `$extensions.ds.responsive` | Yes | Per-viewport multipliers |
| `$extensions.ds.lineHeight` | Yes | Per-viewport line heights |

## References

Use curly brace syntax to reference other tokens:

```yaml
fontFamily: "{font.family.sans}"
```

This resolves to the value at `font.family.sans.$value`.

## Vendor Extensions

The `$extensions.ds` namespace contains Artx-specific metadata:

```yaml
$extensions:
  ds:
    scale: major-third      # Modular scale preset
    base:
      fontSize: 1.5rem      # Base font size
    group: body             # Semantic group
    step: 0                 # Scale position
    responsive:             # Per-viewport multipliers
      vps: 1
      vpxxl: 1.133
    lineHeight:             # Per-viewport line heights
      vps: 1.5
```

This follows the DTCG spec's vendor extension pattern, keeping the format compliant while enabling computation.

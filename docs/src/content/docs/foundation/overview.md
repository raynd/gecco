---
title: Foundation Overview
description: Design foundations — the building blocks of your design system.
---

Nova organizes design tokens into **foundations** — the primitive building blocks that all UI is built upon. Each foundation is a separate package that can be consumed independently.

## Available Foundations

| Foundation | Package | Status |
|------------|---------|--------|
| [Breakpoints](/foundation/breakpoints) | `@nova/foundation-breakpoints` | ✅ Active |
| [Typography](/foundation/typography/overview) | `@nova/foundation-typography` | ✅ Active |
| [Colors](/foundation/colors) | `@nova/foundation-colors` | 🚧 Planned |
| [Spacing](/foundation/spacing) | `@nova/foundation-spacing` | 🚧 Planned |

## Project Structure

```
packages/foundation/
├── breakpoints/
│   └── src/
│       └── breakpoints.yaml     # Viewport breakpoint definitions
│
├── typography/
│   ├── src/
│   │   ├── typography.yaml      # Token definitions
│   │   └── scales.yaml          # Modular scale presets
│   └── build/                   # Generated output
│       ├── css/typo.css
│       ├── scss/typo.scss
│       ├── js/typo.mjs
│       └── json/typo.json
│
├── colors/                      # 🚧 Planned
└── spacing/                     # 🚧 Planned
```

## DTCG Format

All foundation tokens use the [W3C Design Tokens Community Group](https://www.designtokens.org/) format:

```yaml
$schema: "https://www.designtokens.org/schemas/2025.10/format.json"
$type: dimension
$description: "Token description"

group:
  token-name:
    $type: dimension
    $value: "16px"
    $description: "Token purpose"
```

### Key Fields

| Field | Purpose |
|-------|---------|
| `$schema` | DTCG schema reference |
| `$type` | Token type (dimension, typography, fontFamily, etc.) |
| `$value` | The token's value |
| `$description` | Human-readable documentation |
| `$extensions` | Vendor-specific metadata (computation config, etc.) |

## Vendor Extensions

Nova uses `$extensions.ds` for computation metadata that isn't part of the DTCG spec:

```yaml
typography:
  $extensions:
    ds:
      scale: major-third      # Modular scale preset
      base:
        fontSize: 1.5rem      # Base font size

  body-copy:
    $extensions:
      ds:
        step: 0               # Position in scale
        responsive:           # Per-viewport multipliers
          vps: 1
          vpxxl: 1.133
```

This keeps the format DTCG-compliant while enabling Nova's computation features.

## Generation Pipeline

```
foundation/typography/src/typography.yaml
               ↓
       nova typo build
               ↓
foundation/typography/build/css/typo.css
```

Each foundation package:
1. Defines tokens in YAML (source of truth)
2. Generates multiple output formats via CLI
3. Publishes generated output as an npm package

## Next Steps

- [Breakpoints](/foundation/breakpoints) — Viewport breakpoint definitions
- [Typography Overview](/foundation/typography/overview) — Typography system deep dive

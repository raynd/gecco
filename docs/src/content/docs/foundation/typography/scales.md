---
title: Modular Scales
description: Typographic scale presets for harmonious type sizing.
---

Modular scales create harmonious relationships between type sizes using mathematical ratios. Nova includes presets from [Type Scale](https://typescale.com/).

## Available Presets

```yaml
# packages/foundation/typography/src/scales.yaml

scale:
  minor-second:
    $type: number
    $value: 1.067
    $description: "Subtle, nearly imperceptible progression"

  major-second:
    $type: number
    $value: 1.125
    $description: "Gentle progression, good for body-heavy layouts"

  minor-third:
    $type: number
    $value: 1.200
    $description: "Balanced, versatile for most designs"

  major-third:
    $type: number
    $value: 1.250
    $description: "Classic typographic ratio"

  perfect-fourth:
    $type: number
    $value: 1.333
    $description: "Strong contrast, good for editorial"

  augmented-fourth:
    $type: number
    $value: 1.414
    $description: "Dramatic, mathematical (√2)"

  perfect-fifth:
    $type: number
    $value: 1.500
    $description: "Bold contrast, expressive headlines"

  golden-ratio:
    $type: number
    $value: 1.618
    $description: "Classical proportions (φ)"
```

## Scale Comparison

| Preset | Ratio | Step -2 | Step 0 | Step +2 | Step +4 | Step +6 |
|--------|-------|---------|--------|---------|---------|---------|
| minor-second | 1.067 | 1.32rem | 1.5rem | 1.71rem | 1.95rem | 2.22rem |
| major-second | 1.125 | 1.19rem | 1.5rem | 1.90rem | 2.40rem | 3.04rem |
| minor-third | 1.200 | 1.04rem | 1.5rem | 2.16rem | 3.11rem | 4.48rem |
| **major-third** | **1.250** | **0.96rem** | **1.5rem** | **2.34rem** | **3.66rem** | **5.72rem** |
| perfect-fourth | 1.333 | 0.84rem | 1.5rem | 2.67rem | 4.74rem | 8.44rem |
| augmented-fourth | 1.414 | 0.75rem | 1.5rem | 3.00rem | 6.00rem | 12.00rem |
| perfect-fifth | 1.500 | 0.67rem | 1.5rem | 3.38rem | 7.59rem | 17.09rem |
| golden-ratio | 1.618 | 0.57rem | 1.5rem | 3.93rem | 10.29rem | 26.93rem |

*Values assume base = 1.5rem*

## Choosing a Scale

### minor-second (1.067)
- **Use when:** You need many size variations with subtle differences
- **Best for:** Data-dense UIs, dashboards, forms
- **Caution:** Headings may not stand out enough

### major-second (1.125)
- **Use when:** You want gentle contrast
- **Best for:** Body-heavy layouts, documentation, long-form reading
- **Caution:** Limited dramatic impact for hero sections

### minor-third (1.200)
- **Use when:** You need balanced versatility
- **Best for:** Marketing sites, blogs, general purpose
- **This is:** A safe default for most projects

### major-third (1.250) — **Default**
- **Use when:** You want classic typographic harmony
- **Best for:** Editorial, branding, product marketing
- **This is:** Nova's default — strong contrast without being extreme

### perfect-fourth (1.333)
- **Use when:** You want bold editorial impact
- **Best for:** News sites, magazines, feature articles
- **Caution:** Large headings may need responsive scaling

### augmented-fourth (1.414)
- **Use when:** You want mathematical precision (√2)
- **Best for:** Design portfolios, architectural sites
- **Caution:** Dramatic scaling requires careful responsive handling

### perfect-fifth (1.500)
- **Use when:** You want expressive headlines
- **Best for:** Landing pages, hero sections
- **Caution:** Very large headings at high steps

### golden-ratio (1.618)
- **Use when:** You want classical harmony (φ)
- **Best for:** Art, luxury brands, editorial features
- **Caution:** Extreme scaling — use sparingly

## Usage

Reference the scale preset by name in your typography config:

```yaml
typography:
  $extensions:
    ds:
      scale: major-third    # Uses 1.250 ratio
      base:
        fontSize: 1.5rem
```

Or use a numeric value directly:

```yaml
typography:
  $extensions:
    ds:
      scale: 1.333          # Custom ratio
```

## How Scales Work

The modular scale formula:

```
fontSize = base × ratio^step
```

**Example with major-third (1.25):**

| Step | Calculation | Result |
|------|-------------|--------|
| -2 | 1.5 × 1.25^-2 | 0.96rem |
| -1 | 1.5 × 1.25^-1 | 1.20rem |
| 0 | 1.5 × 1.25^0 | 1.50rem |
| +1 | 1.5 × 1.25^1 | 1.88rem |
| +2 | 1.5 × 1.25^2 | 2.34rem |
| +3 | 1.5 × 1.25^3 | 2.93rem |
| +4 | 1.5 × 1.25^4 | 3.66rem |
| +5 | 1.5 × 1.25^5 | 4.58rem |
| +6 | 1.5 × 1.25^6 | 5.72rem |

## Resources

- [Type Scale Calculator](https://typescale.com/)
- [Modular Scale](https://www.modularscale.com/)
- [A More Modern Scale for Web Typography](https://css-tricks.com/a-more-modern-scale-for-web-typography/)

---
title: Typography Overview
description: Responsive typography system with modular scales.
---

Nova's typography system computes font sizes using **modular scales** combined with **per-token responsive multipliers**. This gives you precise control over how each type style scales across viewports.

## The Formula

```
fontSize[viewport] = base × scale^step × responsive[viewport]
```

| Variable | Description |
|----------|-------------|
| `base` | Base font size (e.g., 1.5rem) at step 0 |
| `scale` | Modular scale ratio (e.g., 1.25 for major-third) |
| `step` | Token's position in the scale (0 = base, negative = smaller, positive = larger) |
| `responsive` | Per-token multiplier for each viewport |

## Example: Atlas Heading

```yaml
typography:
  $extensions:
    ds:
      scale: major-third    # 1.250
      base:
        fontSize: 1.5rem

  atlas:
    $extensions:
      ds:
        step: 6
        responsive:
          vps: 1            # 1× at mobile
          vpxxl: 2.4        # 2.4× at large desktop
```

### Calculation

**At mobile (vps):**
```
1.5rem × 1.25^6 × 1 = 1.5 × 3.81 × 1 = 5.72rem
```

**At large desktop (vpxxl):**
```
1.5rem × 1.25^6 × 2.4 = 1.5 × 3.81 × 2.4 = 13.73rem
```

Body text scales subtly (1.5rem → 1.7rem), while display headings scale dramatically (5.7rem → 13.7rem).

## Type Scale

Nova uses traditional typographic names based on historic type sizes:

| Token | Step | Group | Description |
|-------|------|-------|-------------|
| `minion` | -4 | small | Legal text, footnotes |
| `brevier` | -3 | small | Badges, overlines |
| `long-primer` | -2 | small | Captions, timestamps |
| `pica` | -1 | body | Secondary body, nav |
| `body-copy` | 0 | body | Standard body text (baseline) |
| `great-primer` | +1 | body | Lead paragraphs, pull quotes |
| `double-pica` | +2 | heading | Section heading (h4) |
| `paragon` | +3 | heading | Page heading (h3) |
| `trafalgar` | +4 | heading | Hero heading (h2) |
| `canon` | +5 | display | Display heading (h1) |
| `atlas` | +6 | display | Extra large display |

## Groups

Tokens are organized into semantic groups:

| Group | Purpose | Line Height |
|-------|---------|-------------|
| `small` | Fine print, metadata | 1.4 |
| `body` | Reading text | 1.5 |
| `heading` | Section titles | 1.2–1.3 |
| `display` | Hero text | 1.0–1.1 |

Line heights are defined per viewport, allowing tighter line heights on larger screens.

## Generated Output

### CSS Custom Properties

```css
:root {
  /* Static values (viewport-suffixed) */
  --ds-type-body-copy-font-size-vps: 1.5rem;
  --ds-type-body-copy-font-size-vpm: 1.6rem;
  --ds-type-body-copy-font-size-vpxxl: 1.7rem;
  --ds-type-body-copy-line-height-vps: 1.50;
  
  /* Working tokens (responsive) */
  --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vps);
  --ds-type-body-copy-line-height: var(--ds-type-body-copy-line-height-vps);
}

@media (min-width: 768px) {
  :root {
    --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vpm);
  }
}
```

### Usage

Components use **working tokens** — responsive switching is automatic:

```css
.body-text {
  font-size: var(--ds-type-body-copy-font-size);
  line-height: var(--ds-type-body-copy-line-height);
}

.hero-heading {
  font-size: var(--ds-type-atlas-font-size);
  line-height: var(--ds-type-atlas-line-height);
}
```

## Configuration

```yaml
# nova.config.yaml
typo:
  config: ../foundation/typography/src/typography.yaml
  scales: ../foundation/typography/src/scales.yaml
  breakpoints: ../foundation/breakpoints/src/breakpoints.yaml
  output: ../foundation/typography/build
  filename: typo
  prefix: ds
  subject: type
```

## Next Steps

- [Modular Scales](/foundation/typography/scales) — Available scale presets
- [Responsive Sizing](/foundation/typography/responsive) — Per-token responsive multipliers
- [YAML Format](/foundation/typography/yaml-format) — Full YAML reference

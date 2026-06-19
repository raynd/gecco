---
title: Responsive Sizing
description: Per-token responsive multipliers for precise viewport scaling.
---

While modular scales define the relationship *between* type sizes, responsive multipliers control how *each* type size changes across viewports.

## The Problem

Traditional approaches apply the same responsive behavior to all typography:

```css
/* Traditional: same scaling for everything */
h1 { font-size: clamp(2rem, 5vw, 4rem); }
h2 { font-size: clamp(1.5rem, 4vw, 3rem); }
p { font-size: clamp(1rem, 2vw, 1.2rem); }
```

But this doesn't match how typography *should* scale:
- **Body text** needs subtle scaling (16px → 17px)
- **Display headings** need dramatic scaling (40px → 120px)

## The Solution: Per-Token Multipliers

Artx lets you define responsive multipliers for each token:

```yaml
body-copy:
  $extensions:
    ds:
      step: 0
      responsive:
        vps: 1           # 1.5rem at mobile
        vpxxl: 1.133     # 1.7rem at large desktop

atlas:
  $extensions:
    ds:
      step: 6
      responsive:
        vps: 1           # 5.72rem at mobile
        vpxxl: 2.4       # 13.73rem at large desktop
```

**Result:**
- Body text grows 13% (1.5rem → 1.7rem)
- Atlas heading grows 140% (5.72rem → 13.73rem)

## How It Works

The responsive multiplier is applied *after* the modular scale calculation:

```
fontSize[viewport] = base × scale^step × responsive[viewport]
```

### Example: Atlas at vpxxl

```
base (1.5rem) × scale^6 (3.81) × responsive (2.4) = 13.73rem
```

## Defining Responsive Values

### Full Definition

Specify a multiplier for each viewport:

```yaml
atlas:
  $extensions:
    ds:
      responsive:
        vps: 1
        vpm: 1.3
        vpl: 1.6
        vpxl: 2.0
        vpxxl: 2.4
```

### Mobile-First Cascade

Missing viewports inherit from the previous (mobile-first):

```yaml
body-copy:
  $extensions:
    ds:
      responsive:
        vps: 1           # Used for vps
        vpm: 1.067       # Used for vpm, vpl, vpxl
        vpxxl: 1.133     # Used for vpxxl
```

If `vpl` is missing, it uses `vpm`'s value (1.067).

### Flat Scaling

For tokens that shouldn't scale responsively:

```yaml
minion:
  $extensions:
    ds:
      responsive:
        vps: 1
        # All viewports use 1× multiplier
```

## Design Patterns

### Subtle Body Scaling

Body text needs minimal scaling to maintain readability:

```yaml
body-copy:
  responsive:
    vps: 1        # 1.5rem
    vpm: 1.067    # 1.6rem
    vpxxl: 1.133  # 1.7rem
```

### Progressive Heading Scaling

Headings scale more aggressively:

```yaml
double-pica:   # h4
  responsive:
    vps: 1
    vpm: 1.1
    vpl: 1.2
    vpxl: 1.3
    vpxxl: 1.4

trafalgar:     # h2
  responsive:
    vps: 1
    vpm: 1.2
    vpl: 1.4
    vpxl: 1.6
    vpxxl: 1.8
```

### Dramatic Display Scaling

Display text scales most dramatically:

```yaml
atlas:
  responsive:
    vps: 1
    vpm: 1.3
    vpl: 1.6
    vpxl: 2.0
    vpxxl: 2.4
```

## Line Height Scaling

Line heights can also vary by viewport:

```yaml
atlas:
  $extensions:
    ds:
      lineHeight:
        vps: 1.1      # Tighter at large sizes
        vpxxl: 1.0    # Even tighter on huge displays
```

This allows tighter line heights on larger screens where text is bigger.

## Generated CSS

```css
:root {
  /* Static values */
  --ds-type-atlas-font-size-vps: 5.72rem;
  --ds-type-atlas-font-size-vpm: 7.44rem;
  --ds-type-atlas-font-size-vpxxl: 13.73rem;
  --ds-type-atlas-line-height-vps: 1.10;
  --ds-type-atlas-line-height-vpxxl: 1.00;
  
  /* Working tokens */
  --ds-type-atlas-font-size: var(--ds-type-atlas-font-size-vps);
  --ds-type-atlas-line-height: var(--ds-type-atlas-line-height-vps);
}

@media (min-width: 768px) {
  :root {
    --ds-type-atlas-font-size: var(--ds-type-atlas-font-size-vpm);
  }
}

@media (min-width: 1920px) {
  :root {
    --ds-type-atlas-font-size: var(--ds-type-atlas-font-size-vpxxl);
    --ds-type-atlas-line-height: var(--ds-type-atlas-line-height-vpxxl);
  }
}
```

## Tips

1. **Start with 1× at mobile** — Use `vps: 1` as your baseline
2. **Scale body text minimally** — 1.0 → 1.2× is usually enough
3. **Scale display text dramatically** — 1.0 → 2.5× creates visual impact
4. **Reduce line height at large sizes** — Big text needs tighter leading
5. **Test at every breakpoint** — Preview output with `--dry-run`

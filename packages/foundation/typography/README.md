# @nova/foundation-typography

Typography design tokens — font sizes and line heights with modular scale computation.

## Structure

```
src/
├── typography.yaml    # DTCG-compliant token definitions
└── scales.yaml        # Modular scale presets
build/
├── css/typo.css
├── scss/typo.scss
├── js/typo.mjs
└── json/typo.json
```

## Type Scale

11 named types using modular scale + responsive multipliers:

| Name | Group | Step | Use Case |
|------|-------|------|----------|
| minion | small | -4 | Legal text, footnotes |
| brevier | small | -3 | Badges, overlines |
| long-primer | small | -2 | Captions, timestamps |
| pica | body | -1 | Secondary body text, navigation |
| body-copy | body | 0 | Standard body text (baseline) |
| great-primer | body | +1 | Lead paragraph, intro text |
| double-pica | heading | +2 | Section heading |
| paragon | heading | +3 | Page heading |
| trafalgar | heading | +4 | Hero heading |
| canon | display | +5 | Display heading — large |
| atlas | display | +6 | Display heading — extra large |

## Computation

```
fontSize[viewport] = base × scale^step × responsive[viewport]
```

- **base** — Base font size at step 0 (e.g., 1.5rem)
- **scale** — Modular scale ratio (e.g., 1.25 for major-third)
- **responsive** — Per-token, per-viewport multipliers

Body text scales subtly (1.5rem → 1.7rem), while display headings scale dramatically (5.7rem → 13.7rem).

## Usage

```css
@import '@nova/foundation-typography/build/css/typo.css';

.heading {
  font-size: var(--ds-type-trafalgar-font-size);
  line-height: var(--ds-type-trafalgar-line-height);
}
```

## Format

DTCG-compliant (W3C Design Tokens Community Group).

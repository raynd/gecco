---
title: Using in Your Project
description: How to use Artx tokens in your own project.
---

## Installing Generated Tokens

### Option 1: Copy Build Output

Copy the generated files from `packages/foundation/typography/build/` to your project.

### Option 2: npm Package (Future)

```sh
pnpm add @artx/foundation-typography
```

## Using CSS Tokens

### Import

```css
@import '@artx/foundation-typography/build/css/typo.css';
/* or copy and import locally */
@import './tokens/typo.css';
```

### Usage

Use **working tokens** (without viewport suffix) — they switch automatically via media queries:

```css
.body-text {
  font-size: var(--ds-type-body-copy-font-size);
  line-height: var(--ds-type-body-copy-line-height);
}

.page-heading {
  font-size: var(--ds-type-paragon-font-size);
  line-height: var(--ds-type-paragon-line-height);
  letter-spacing: -0.015em;
}

.hero-display {
  font-size: var(--ds-type-atlas-font-size);
  line-height: var(--ds-type-atlas-line-height);
  font-weight: 800;
  letter-spacing: -0.03em;
}
```

### Static Values

If you need viewport-specific values (rare), use the suffixed tokens:

```css
.custom-element {
  font-size: var(--ds-type-body-copy-font-size-vps); /* Always mobile size */
}
```

## Using SCSS Tokens

```scss
@import '@artx/foundation-typography/build/scss/typo.scss';

.body-text {
  font-size: $ds-type-body-copy-font-size-vps;
  
  @media (min-width: 768px) {
    font-size: $ds-type-body-copy-font-size-vpm;
  }
}
```

## Using JavaScript Tokens

```js
import tokens from '@artx/foundation-typography/build/js/typo.mjs';

// Access values
const bodyFontSize = tokens['ds-type-body-copy'].vps['font-size'];
// "1.5rem"
```

### With CSS-in-JS

```js
import tokens from './typo.mjs';

const styles = {
  body: {
    fontSize: tokens['ds-type-body-copy'].vps['font-size'],
    lineHeight: tokens['ds-type-body-copy'].vps['line-height'],
  },
};
```

## Using JSON Tokens

```json
{
  "ds-type-body-copy": {
    "vps": {
      "font-size": "1.5rem",
      "line-height": "1.50"
    },
    "vpm": {
      "font-size": "1.6rem",
      "line-height": "1.50"
    }
  }
}
```

### With Tailwind

Transform JSON to Tailwind config:

```js
// tailwind.config.js
const tokens = require('./typo.json');

module.exports = {
  theme: {
    extend: {
      fontSize: {
        'body': tokens['ds-type-body-copy'].vps['font-size'],
        'heading': tokens['ds-type-paragon'].vps['font-size'],
        'display': tokens['ds-type-atlas'].vps['font-size'],
      },
    },
  },
};
```

## Best Practices

### 1. Use Working Tokens

Always use unsuffixed tokens for responsive behavior:

```css
/* ✓ Good — responsive */
font-size: var(--ds-type-body-copy-font-size);

/* ✗ Avoid — fixed to one viewport */
font-size: var(--ds-type-body-copy-font-size-vps);
```

### 2. Combine with Font Properties

Tokens provide `font-size` and `line-height`. Add other properties manually:

```css
.heading {
  font-size: var(--ds-type-trafalgar-font-size);
  line-height: var(--ds-type-trafalgar-line-height);
  font-weight: 700;                  /* From token definition */
  letter-spacing: -0.02em;           /* From token definition */
  font-family: var(--ds-font-sans);
}
```

### 3. Create Utility Classes

```css
/* Typography utilities */
.type-body { font-size: var(--ds-type-body-copy-font-size); line-height: var(--ds-type-body-copy-line-height); }
.type-heading { font-size: var(--ds-type-paragon-font-size); line-height: var(--ds-type-paragon-line-height); }
.type-display { font-size: var(--ds-type-atlas-font-size); line-height: var(--ds-type-atlas-line-height); }
```

# @nova/foundation-colors

🚧 **Planned** — Color tokens for the design system.

## Overview

Color tokens will include:

- **Primitives** — Raw color values (palettes)
- **Semantic** — Contextual colors (text, background, border)
- **Component** — Component-specific colors
- **Themes** — Light/dark mode support

## Structure (Planned)

```
src/
├── colors.yaml        # DTCG-compliant color definitions
└── themes/
    ├── light.yaml
    └── dark.yaml
build/
├── css/colors.css
├── scss/colors.scss
├── js/colors.mjs
└── json/colors.json
```

## Installation (Future)

```sh
pnpm add @nova/foundation-colors
```

## Usage (Future)

```css
@import '@nova/foundation-colors/build/css/colors.css';

.button {
  background-color: var(--ds-color-brand-primary);
  color: var(--ds-color-text-on-primary);
}
```

## CLI Command (Future)

```sh
nova colors build --format css
```

## Format

DTCG-compliant (W3C Design Tokens Community Group).

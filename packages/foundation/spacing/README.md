# @nova/foundation-spacing

🚧 **Planned** — Spacing tokens for the design system.

## Overview

Spacing tokens will include:

- **Scale** — Base spacing unit and multipliers
- **Inset** — Padding patterns (symmetric, squish, stretch)
- **Stack** — Vertical rhythm (margins between elements)
- **Inline** — Horizontal spacing

## Structure (Planned)

```
src/
└── spacing.yaml       # DTCG-compliant spacing definitions
build/
├── css/spacing.css
├── scss/spacing.scss
├── js/spacing.mjs
└── json/spacing.json
```

## Installation (Future)

```sh
pnpm add @nova/foundation-spacing
```

## Usage (Future)

```css
@import '@nova/foundation-spacing/build/css/spacing.css';

.card {
  padding: var(--ds-space-inset-md);
  margin-bottom: var(--ds-space-stack-lg);
}
```

## CLI Command (Future)

```sh
nova spacing build --format css
```

## Format

DTCG-compliant (W3C Design Tokens Community Group).

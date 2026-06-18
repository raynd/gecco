---
title: Quick Start
description: Get up and running with Nova in minutes.
---

## Prerequisites

- [Node.js](https://nodejs.org/) >= 18
- [pnpm](https://pnpm.io/) >= 9
- [Rust](https://www.rust-lang.org/) >= 1.70

## Installation

### Clone and Install

```sh
git clone https://github.com/your-org/nova.git
cd nova
pnpm install
```

### Build the CLI

```sh
cd packages/generator
cargo build
```

## Generate Tokens

### Validate Configuration

```sh
cargo run --bin nova -- typo validate
# ✓ Config is valid
```

### Build Typography Tokens

```sh
# CSS (default)
cargo run --bin nova -- typo build --format css

# All formats
cargo run --bin nova -- typo build --format scss
cargo run --bin nova -- typo build --format js
cargo run --bin nova -- typo build --format json
```

Output files are generated in `packages/foundation/typography/build/`:

```
build/
├── css/typo.css
├── scss/typo.scss
├── js/typo.mjs
└── json/typo.json
```

### Preview Output

```sh
cargo run --bin nova -- typo build --dry-run
```

## Using Generated Tokens

### CSS

```css
@import '@nova/foundation-typography/build/css/typo.css';

.body-text {
  font-size: var(--ds-type-body-copy-font-size);
  line-height: var(--ds-type-body-copy-line-height);
}

.hero-heading {
  font-size: var(--ds-type-atlas-font-size);
  line-height: var(--ds-type-atlas-line-height);
}
```

### SCSS

```scss
@import '@nova/foundation-typography/build/scss/typo.scss';

.body-text {
  font-size: $ds-type-body-copy-font-size;
  line-height: $ds-type-body-copy-line-height;
}
```

### JavaScript

```js
import { dsTypeBodyCopy, dsTypeAtlas } from '@nova/foundation-typography/build/js/typo.mjs';

const styles = {
  fontSize: dsTypeBodyCopy.vps.fontSize,
  lineHeight: dsTypeBodyCopy.vps.lineHeight,
};
```

## Development Workflow

```sh
# Run tests
cd packages/generator && cargo test

# Check for errors
cargo clippy

# Format code
cargo fmt
```

## Documentation

```sh
# Start docs server
pnpm dev:docs
# Open http://localhost:4321
```

## Next Steps

- [Architecture](/architecture) — Understand the hexagonal design
- [Typography Overview](/foundation/typography/overview) — How typography computation works
- [CLI Commands](/cli/commands) — Full command reference

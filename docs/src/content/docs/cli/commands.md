---
title: Commands
description: Nova CLI command reference.
---

## Command Structure

```
nova
└── typo                    Typography token generation
    ├── validate            Validate configuration
    ├── build               Generate tokens
    └── clean               Remove generated files
```

## typo validate

Validate the YAML configuration without generating output.

```sh
nova typo validate
```

### Output

```
✓ Config is valid
```

Or with errors:

```
Error: Missing required field 'scale' in typography.$extensions.ds
```

## typo build

Generate typography tokens from YAML configuration.

```sh
nova typo build [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--format <FORMAT>` | Output format: `css`, `scss`, `js`, `json` | `css` |
| `--dry-run` | Print output to stdout without writing files | `false` |
| `-q, --quiet` | Suppress success messages (CI-friendly) | `false` |

### Examples

```sh
# Generate CSS (default)
nova typo build

# Generate SCSS
nova typo build --format scss

# Generate JavaScript ES module
nova typo build --format js

# Generate JSON
nova typo build --format json

# Preview without writing
nova typo build --dry-run
nova typo build --format scss --dry-run
```

### Output Files

| Format | File | Description |
|--------|------|-------------|
| `css` | `typo.css` | CSS custom properties with media queries |
| `scss` | `typo.scss` | SCSS variables |
| `js` | `typo.mjs` | ES module exports |
| `json` | `typo.json` | Structured JSON |

### Generated CSS

```css
/**
 * Do not edit directly, this file was auto-generated.
 */

:root {
  /* Static values (viewport-suffixed) */
  --ds-type-body-copy-font-size-vps: 1.5rem;
  --ds-type-body-copy-line-height-vps: 1.50;
  --ds-type-body-copy-font-size-vpm: 1.6rem;
  --ds-type-body-copy-line-height-vpm: 1.50;
  --ds-type-body-copy-font-size-vpxxl: 1.7rem;
  --ds-type-body-copy-line-height-vpxxl: 1.50;
  
  /* ... more static values ... */
}

/* Working tokens (responsive) */
:root {
  --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vps);
  --ds-type-body-copy-line-height: var(--ds-type-body-copy-line-height-vps);
}

@media (min-width: 768px) {
  :root {
    --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vpm);
  }
}

@media (min-width: 1920px) {
  :root {
    --ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vpxxl);
  }
}
```

## typo clean

Remove generated token files.

```sh
nova typo clean
```

### Output

```
✓ Removed build/css/typo.css
✓ Removed build/scss/typo.scss
✓ Removed build/js/typo.mjs
✓ Removed build/json/typo.json
```

## Global Options

| Option | Description |
|--------|-------------|
| `--help` | Show help |
| `--version` | Show version |

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Success |
| `1` | Error (invalid config, missing files, etc.) |

## CI/CD Usage

Nova is designed to work well in CI/CD pipelines:

### Quiet Mode

Use `-q` / `--quiet` to suppress success messages:

```sh
nova typo build --format css -q
nova typo validate -q
```

### GitHub Actions Example

```yaml
name: Build Tokens

on:
  push:
    paths:
      - 'packages/foundation/**'

jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      
      - name: Install Rust
        uses: dtolnay/rust-action@stable
      
      - name: Build CLI
        run: cd packages/generator && cargo build --release
      
      - name: Validate config
        run: cd packages/generator && cargo run --release --bin nova -- typo validate -q
      
      - name: Generate tokens
        run: |
          cd packages/generator
          cargo run --release --bin nova -- typo build --format css -q
          cargo run --release --bin nova -- typo build --format scss -q
          cargo run --release --bin nova -- typo build --format js -q
          cargo run --release --bin nova -- typo build --format json -q
      
      - name: Commit generated files
        run: |
          git config user.name "github-actions[bot]"
          git config user.email "github-actions[bot]@users.noreply.github.com"
          git add packages/foundation/typography/build/
          git diff --staged --quiet || git commit -m "chore: regenerate tokens"
          git push
```

### Dry Run for Verification

```sh
# Verify output without writing files
nova typo build --dry-run > /dev/null && echo "Build OK"
```

## Future Commands

```sh
# Colors (planned)
nova colors validate
nova colors build

# Spacing (planned)
nova spacing validate
nova spacing build

# Initialize new project (planned)
nova init
```

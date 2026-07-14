# @raynd/artx-cli

Artx CLI — Design system token generator.

## Installation

This package is published to GitHub Packages. Configure `.npmrc` first:

```
@raynd:registry=https://npm.pkg.github.com
//npm.pkg.github.com/:_authToken=<YOUR_GITHUB_PAT>
```

Then install:

```bash
pnpm add -D @raynd/artx-cli
```

Or use `@raynd/artx-create` to scaffold a complete project:

```bash
pnpm dlx @raynd/artx-create
```

## Commands

| Command | Description |
|---------|-------------|
| `artx init [dir]` | Initialize a new project |
| `artx build [domain]` | Build tokens for one or all domains |
| `artx validate [domain]` | Validate configuration |
| `artx clean [domain]` | Remove generated files |

### Options

```bash
artx init --template minimal  # Use minimal template
artx init --prefix myds       # Custom token prefix
artx build --format css       # Override output format
artx build --dry-run          # Preview without writing
```

## Configuration

Create an `artx.config.yaml`:

```yaml
settings:
  prefix: "ds"
  output: ./build

domains:
  typography:
    source:
      type: yaml
      config: ./tokens/typography.yaml
      scales: ./tokens/scales.yaml
      breakpoints: ./tokens/breakpoints.yaml
    output:
      directory: typography
      filename: tokens
      formats: [css, scss, js, json]
    naming:
      static: "{prefix}-type-{name}-{property}-{viewport}"
      working: "{prefix}-type-{name}-{property}"
    subject: type
```

## Output

Generates tokens in multiple formats:

- **CSS** — Custom properties with responsive media queries
- **SCSS** — Variables and mixins
- **JS** — ES modules
- **JSON** — Structured data

## DTCG Compliance

Token files follow the [Design Tokens Community Group specification](https://www.designtokens.org/tr/2025.10/format/).

## License

MIT

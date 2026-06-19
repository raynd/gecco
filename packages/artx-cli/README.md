# @artx/cli

Artx CLI — Design system token generator.

## Installation

```bash
npm install -g @artx/cli
```

Or use via npx:

```bash
npx @artx/cli init my-project
```

## Quick Start

```bash
# Create a new project
artx init my-design-system

# Build tokens
cd my-design-system
artx build

# Validate configuration
artx validate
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

domains:
  typography:
    source:
      type: yaml
      config: ./tokens/typography.yaml
      scales: ./tokens/scales.yaml
      breakpoints: ./tokens/breakpoints.yaml
    output:
      directory: ./build/typography
      filename: tokens
      formats: [css, scss, js, json]
    subject: type
```

## DTCG Compliance

Token files follow the [Design Tokens Community Group specification](https://www.designtokens.org/tr/2025.10/format/).

## License

MIT

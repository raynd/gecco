# create-artx

Create a new Artx design system project with a single command.

## Usage

```bash
# With npm
npm create artx@latest

# With pnpm
pnpm create artx@latest

# With yarn
yarn create artx

# Or run directly with npx
npx create-artx@latest
```

## Interactive Mode

Running `create-artx` without arguments starts an interactive wizard:

```bash
npx create-artx
```

You'll be prompted for:

- **Project name** — The name of your new project directory
- **Template** — Choose from:
  - `default` — Full-featured setup with all design tokens
  - `minimal` — Lightweight starter with essential tokens only
- **Token prefix** — Custom prefix for your CSS custom properties (e.g., `--my-color-primary`)

## Programmatic Usage

You can also pass options directly:

```bash
npx create-artx my-design-system --template default --prefix artx
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--template, -t` | Project template (`default` or `minimal`) | `default` |
| `--prefix, -p` | CSS custom property prefix | `artx` |

## What's Generated

The scaffolded project includes:

- Design token configuration (`artx.config.json`)
- Pre-configured token files for colors, spacing, typography
- Build scripts for generating CSS custom properties
- TypeScript configuration
- Development tooling setup

## Development

```bash
# Install dependencies
pnpm install

# Build the package
pnpm build

# Run in development mode
pnpm dev
```

## License

MIT

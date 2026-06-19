# @raynd/artx-create

Create a new Artx design system project with a single command.

## Installation

This package is published to GitHub Packages. Configure `.npmrc` first:

```
@raynd:registry=https://npm.pkg.github.com
//npm.pkg.github.com/:_authToken=<YOUR_GITHUB_PAT>
```

## Usage

```bash
# With pnpm
pnpm dlx @raynd/artx-create

# With npm
npx @raynd/artx-create

# With yarn
yarn dlx @raynd/artx-create
```

## Interactive Mode

Running the command starts an interactive wizard that prompts for:

- **Project name** — The name of your new project directory
- **Template** — Choose from:
  - `default` — Full-featured setup with typography, scales, and breakpoints
  - `minimal` — Lightweight starter with basic tokens
- **Token prefix** — Custom prefix for CSS custom properties (e.g., `--ds-type-body-font-size`)

## What's Generated

The scaffolded project includes:

```
my-design-system/
├── tokens/
│   ├── typography.yaml      # DTCG-compliant typography tokens
│   ├── scales.yaml          # Modular scale presets (default only)
│   └── breakpoints.yaml     # Responsive breakpoints (default only)
├── artx.config.yaml         # Artx configuration
├── package.json             # With @raynd/artx-cli dependency
├── README.md
└── .gitignore
```

After scaffolding:

```bash
cd my-design-system
pnpm install          # Installs artx-cli (downloads binary)
pnpm build            # Generates CSS/SCSS/JS/JSON tokens
```

## DTCG Compliance

Token files follow the [Design Tokens Community Group specification](https://www.designtokens.org/tr/2025.10/format/).

## License

MIT

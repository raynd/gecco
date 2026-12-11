# @raynd/gecco-engine

Gecco CLI — Design system token generator.

## Installation

This package is published to GitHub Packages. Configure `.npmrc` first:

```
@raynd:registry=https://npm.pkg.github.com
//npm.pkg.github.com/:_authToken=<YOUR_GITHUB_PAT>
```

Then install:

```bash
pnpm add -D @raynd/gecco-engine
```

Or use `@raynd/gecco-create` to scaffold a complete project:

```bash
pnpm dlx @raynd/gecco-create
```

## Commands

| Command | Description |
|---------|-------------|
| `gecco init [dir]` | Initialize a new project |
| `gecco build [domain]` | Build tokens for one or all domains |
| `gecco validate [domain]` | Validate configuration |
| `gecco clean [domain]` | Remove generated files |

### Options

```bash
gecco init --template minimal  # Use minimal template
gecco init --prefix myds       # Custom token prefix
gecco build --format css       # Override output format
gecco build --dry-run          # Preview without writing
```

## Configuration

Create an `gecco.config.yaml`:

```yaml
settings:
  prefix: "ds"
  output: ./build

domains:
  typography:
    source:
      type: file
      config: ./tokens/typography.yaml
      scales: ./tokens/scales.yaml
    output:
      directory: typography
      filename: tokens
      formats: [css, scss, js, json]
    naming:
      static: "{prefix}-type-{name}-{property}-{viewport}"
      working: "{prefix}-type-{name}-{property}"
    subject: type
```

Responsive projects also declare one `domains.viewports` source containing
static `viewport.<name>` dimension tokens. Use lowercase identifiers, distinct
non-negative pixel widths and one `0px` base. Widths determine order; responsive
source names must match the contract without aliases or fallback definitions.

### Figma source

A domain can also fetch tokens live from Figma Variables instead of a file:

```yaml
domains:
  colors:
    source:
      type: figma
      figma:
        file_key: "<figma-file-key>"
        pat_env: "FIGMA_PAT" # env var holding your Figma Personal Access Token
        collections: ["Color Semantic"]
        mode: light
    output:
      directory: colors
      formats: [css, scss, js, json, manifest, storybook]
    subject: color
```

Export the PAT before running `gecco build`/`gecco validate`:

```bash
export FIGMA_PAT="figd_..."
```

See the [Figma Adapter documentation](https://raynd.github.io/gecco/adapters/figma/)
for the full field reference, PAT rotation guidance, and troubleshooting, and
[`examples/storybook-figma`](../../../examples/storybook-figma) for a runnable
end-to-end example.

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

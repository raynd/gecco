# Artx — Internal Documentation

Developer documentation for contributing to Artx.

## Project Structure

```
artx/
├── packages/
│   ├── artx-cli/           # Rust CLI (@raynd/artx-cli)
│   ├── artx-create/        # Project scaffolder (@raynd/artx-create)
│   └── artx-website/       # Public marketing website (artx.dev)
├── packages/artx-create/templates/ # Starter templates
├── schemas/                # JSON schemas
├── examples/               # Example integrations (planned)
└── docs/                   # Internal docs (you are here)
```

## Development

```sh
# Install dependencies
pnpm install

# Run CLI via cargo (dev mode)
pnpm cli --help
pnpm cli init my-project
pnpm cli build
pnpm cli validate

# Build CLI (release binary)
pnpm build:cli

# Run tests
pnpm test:cli

# Run website locally
pnpm dev:website
```

## Architecture

Artx uses **hexagonal architecture** (ports & adapters):

```
┌───────────────────────────┐     ┌────────────────────────────┐     ┌──────────────────────────┐
│ Parser/Input Adapter      │────▶│ Domain + Resolver + Bridge │────▶│ Renderer Adapters        │
│ (source.type: file/figma) │     │ (pure core orchestration)  │     │ (CSS/SCSS/JS/JSON)       │
└───────────────────────────┘     └────────────────────────────┘     └──────────────────────────┘
```

### Crate Structure

| Crate | Purpose |
|-------|---------|
| `artx-core` | DTCG domain models, naming, resolver, renderer port |
| `artx-parser` | JSON/YAML token parsing into resolved batches |
| `artx-generate` | Scale/token generation from presets/config |
| `artx-render-css` | CSS custom properties renderer |
| `artx-render-scss` | SCSS variables renderer |
| `artx-render-js` | ES modules renderer |
| `artx-render-json` | JSON renderer |
| `artx-cli` | CLI entry point; runs parse -> resolve -> bridge -> render |

## CLI Commands

### `artx init`

Initialize a new project.

```sh
artx init                     # Current directory
artx init my-project          # Create in ./my-project
artx init --template minimal  # Use minimal template
artx init --prefix acme       # Custom token prefix
artx init --force             # Overwrite existing files
artx init --quiet             # Suppress output
```

### `artx build`

Generate tokens.

```sh
artx build                    # Build all domains
artx build typography         # Build specific domain
artx build --format css       # Override output format
artx build --dry-run          # Preview without writing files
artx build --quiet            # Suppress success messages
```

### `artx validate`

Validate configuration without generating output.

```sh
artx validate                 # Validate all domains
artx validate typography      # Validate specific domain
artx validate --quiet         # Suppress success messages
```

### `artx clean`

Remove generated files.

```sh
artx clean                    # Clean all domains
artx clean typography         # Clean specific domain
artx clean --quiet            # Suppress success messages
```

## Configuration

### `artx.config.yaml`

```yaml
settings:
  prefix: "ds"                    # Token prefix
  output: ./build                    # Token prefix

domains:
  typography:
    source:
      type: file                  # Source type (file auto-detects JSON/YAML)
      config: ./tokens/typography.tokens.yaml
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

## DTCG Token Format

Tokens follow the [W3C Design Tokens Community Group](https://www.designtokens.org/) specification.

### Typography Token

```yaml
typography:
  body:
    $type: typography
    $description: "Base body text"
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 400
    $extensions:
      ds:
        group: body
        step: 0                   # Position in modular scale
        responsive:               # Per-viewport multipliers
          sm: 1
          md: 1.067
          xl: 1.133
        lineHeight:               # Per-viewport line heights
          sm: 1.6
```

### Scale Token

```yaml
scale:
  major-third:
    $type: number
    $value: 1.250
    $description: "Classic typographic ratio"
```

### Breakpoint Token

```yaml
breakpoint:
  sm:
    $type: dimension
    $value:
      value: 640
      unit: px
    $description: "Small viewport"
```

## Typography Computation

```
fontSize[viewport] = base × scale^step × responsive[viewport]
```

- **base**: Base font size at step 0 (e.g., `1rem`)
- **scale**: Modular ratio (e.g., `1.25` for major-third)
- **step**: Position in scale (negative = smaller, positive = larger)
- **responsive**: Per-viewport multiplier

### Example

```
base = 1rem
scale = 1.25 (major-third)
step = 2 (heading)
responsive[xl] = 1.3

fontSize = 1 × 1.25² × 1.3 = 2.03rem
```

## Token Naming

Configurable patterns with placeholders:

| Placeholder | Description | Example |
|-------------|-------------|---------|
| `{prefix}` | Global namespace | `ds` |
| `{subject}` | Token domain | `type` |
| `{group}` | Semantic group | `heading` |
| `{name}` | Token name | `body` |
| `{property}` | CSS property | `font-size` |
| `{viewport}` | Breakpoint | `sm` |

### Output Patterns

- **Static**: `{prefix}-{subject}-{name}-{property}-{viewport}` → `ds-type-body-font-size-sm`
- **Working**: `{prefix}-{subject}-{name}-{property}` → `ds-type-body-font-size`

## Output Formats

### CSS

```css
:root {
  --ds-type-body-font-size-sm: 1rem;
  --ds-type-body-font-size-md: 1.067rem;
}

:root {
  --ds-type-body-font-size: var(--ds-type-body-font-size-sm);
}

@media (min-width: 768px) {
  :root {
    --ds-type-body-font-size: var(--ds-type-body-font-size-md);
  }
}
```

### SCSS

```scss
$ds-type-body-font-size-sm: 1rem;
$ds-type-body-font-size-md: 1.067rem;
```

### JavaScript

```js
export const dsTypeBodyFontSizeSm = '1rem';
export const dsTypeBodyFontSizeMd = '1.067rem';
```

### JSON

```json
{
  "ds-type-body-font-size-sm": "1rem",
  "ds-type-body-font-size-md": "1.067rem"
}
```

## Modular Scales

| Scale | Ratio | Use Case |
|-------|-------|----------|
| Minor Second | 1.067 | Subtle, dense UI |
| Major Second | 1.125 | Body-heavy layouts |
| Minor Third | 1.200 | Balanced, versatile |
| Major Third | 1.250 | Classic typographic ratio |
| Perfect Fourth | 1.333 | Editorial, strong contrast |
| Augmented Fourth | 1.414 | Dramatic (√2) |
| Perfect Fifth | 1.500 | Bold contrast |
| Golden Ratio | 1.618 | Classical proportions (φ) |

## Mobile-First Cascade

Missing viewport values inherit from the previous viewport:

```yaml
responsive:
  sm: 1.0
  xl: 1.5
# Result: sm=1.0, md=1.0, lg=1.0, xl=1.5, 2xl=1.5
```

## Scripts Reference

| Script | Description |
|--------|-------------|
| `pnpm cli <args>` | Run CLI via cargo (dev mode) |
| `pnpm dev:website` | Start website dev server |
| `pnpm build` | Build all packages |
| `pnpm build:cli` | Build Rust CLI (release) |
| `pnpm build:create` | Build scaffolder |
| `pnpm build:website` | Build website |
| `pnpm test` | Run all tests |
| `pnpm test:cli` | Run Rust tests |
| `pnpm lint` | Lint with Biome |
| `pnpm lint:fix` | Lint and auto-fix |
| `pnpm format` | Format code |
| `pnpm sort-pkg` | Sort package.json files |
| `pnpm clean` | Remove build artifacts |

## Code Conventions

### Rust

- Domain code has no I/O or serde
- Adapters implement port traits
- Use `anyhow` for CLI errors, `thiserror` for domain errors
- 4-space indentation

### TypeScript

- Strict mode enabled
- ES modules
- 2-space indentation

## Pre-commit Hooks

The project uses **husky** + **lint-staged** + **commitlint** for pre-commit checks:

- **lint-staged**: Runs Biome on staged `.ts`, `.js`, `.json` files
- **commitlint**: Enforces [Conventional Commits](https://www.conventionalcommits.org/)

### Commit Message Format

```
<type>: <description>

# Examples:
feat: add color domain support
fix: correct viewport cascade order
ci: update GitHub Actions to Node.js 24
docs: update installation instructions
```

Valid types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`

## Publishing

Packages are published to **GitHub Packages** (not npm):

| Package | Registry |
|---------|----------|
| `@raynd/artx-cli` | `npm.pkg.github.com` |
| `@raynd/artx-create` | `npm.pkg.github.com` |

### Current Version

`0.2.0`

### Consuming Packages

Users need a `.npmrc` file with GitHub Packages auth:

```
@raynd:registry=https://npm.pkg.github.com
//npm.pkg.github.com/:_authToken=<PAT_WITH_READ_PACKAGES_SCOPE>
```

### Creating a Release

```sh
# Bump version in both package.json files
# packages/artx-cli/package.json
# packages/artx-create/package.json

# Commit and tag
git add -A
git commit -m "chore: bump version to 0.1.7"
git tag v0.1.7
git push && git push --tags
```

The `release.yml` workflow will:
1. Build binaries for all 5 platforms
2. Create GitHub release with binaries
3. Publish `@raynd/artx-cli` to GitHub Packages
4. Publish `@raynd/artx-create` to GitHub Packages

## CI/CD

### On push/PR to main (`ci.yml`)

1. Test Rust CLI (`cargo test --all`)
2. Build TypeScript packages
3. Lint with Biome

### On tag `v*` (`release.yml`)

1. Build binaries for all platforms (macOS x64/arm64, Linux x64/arm64, Windows x64)
2. Create GitHub release with binaries
3. Publish `@raynd/artx-cli` to GitHub Packages
4. Publish `@raynd/artx-create` to GitHub Packages

### GitHub Actions Versions

All actions use Node.js 24 compatible versions:
- `actions/checkout@v5`
- `actions/setup-node@v5`
- `actions/cache@v5`
- `actions/upload-artifact@v6`
- `actions/download-artifact@v7`
- `pnpm/action-setup@v6`
- `softprops/action-gh-release@v3`

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make changes with tests
4. Run `pnpm test:cli` and `pnpm lint`
5. Commit with conventional commit message (enforced by commitlint)
6. Submit a pull request

## Binary Publishing (Postinstall)

The `@raynd/artx-cli` package uses a postinstall script to download pre-built binaries from GitHub Releases. This allows users to install the CLI without needing Rust installed locally.

### How it works

1. User installs `@raynd/artx-cli` via npm/pnpm
2. Postinstall script runs: `scripts/postinstall.js`
3. Script detects platform/architecture (macOS arm64/x64, Linux x64, Windows x64)
4. Binary is downloaded from: `https://github.com/raynd/artx/releases/download/v<VERSION>/<BINARY_NAME>.tar.gz`
5. Binary is extracted to `packages/artx-cli/bin/artx`
6. Wrapper script `bin/artx` executes the binary

### Automated binary builds (`release-binaries.yml`)

When a release tag is pushed (`v*`):

1. **Build Matrix** (parallel):
   - macOS arm64 binary
   - macOS x64 binary
   - Linux x64 binary
   - Windows x64 binary

2. **Packaging**:
   - Unix: tar.gz format
   - Windows: zip format

3. **Release Creation**:
   - All binaries uploaded to GitHub Release
   - Release notes auto-generated

### Manual binary upload (if CI fails)

If binaries need to be manually uploaded:

```bash
cd /tmp/artx-binaries
gh release upload v0.2.0 artx-darwin-*.tar.gz artx-linux-*.tar.gz --repo raynd/artx
```

### Troubleshooting binary downloads

If binary download fails during `npm install`:

1. **Check release exists**: https://github.com/raynd/artx/releases
2. **Check CI workflow ran**: https://github.com/raynd/artx/actions
3. **Manual build from source**:
   ```bash
   cd node_modules/@raynd/artx-cli
   cargo build --release
   mkdir -p bin && cp target/release/artx bin/
   ```
4. **Skip postinstall**: `ARTX_SKIP_POSTINSTALL=1 npm install`

### Binary wrapper error messages

If the binary is not found when running `artx` command, the wrapper script (`bin/artx`) shows:
- Why the binary is missing
- Steps to build from source
- Steps to download manually
- Link to troubleshooting guide

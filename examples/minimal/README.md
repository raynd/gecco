# Artx Minimal Example

A minimal example showing how to use Artx to generate design tokens for a vanilla HTML/CSS project.

## Setup

```bash
pnpm install
```

## Build Tokens

```bash
pnpm build
```

This generates `build/tokens.css` with CSS custom properties for typography.

## Run

```bash
pnpm dev
```

Opens a local dev server at `http://localhost:8080` showing the generated tokens in action.

## Project Structure

```
├── artx.config.yaml         # Artx configuration
├── tokens/                  # Token sources (DTCG format)
│   ├── typography.yaml      # Typography definitions
│   ├── scales.yaml          # Modular scale presets
│   └── breakpoints.yaml     # Responsive breakpoints
├── build/                   # Generated output (git-ignored)
│   └── tokens.css           # Compiled CSS custom properties
└── index.html               # Demo page
```

## Token Configuration

The `artx.config.yaml` defines how tokens are compiled:

```yaml
settings:
  prefix: "ds"  # All tokens start with --ds-

domains:
  typography:
    source:
      type: yaml
      config: ./tokens/typography.yaml
      scales: ./tokens/scales.yaml
      breakpoints: ./tokens/breakpoints.yaml
    output:
      directory: ./build
      formats: [css]  # Generates CSS custom properties
```

## Using Tokens

In your CSS, reference tokens as custom properties:

```css
body {
  font-family: var(--ds-font-family-sans);
  font-size: var(--ds-typography-body-fontSize);
  font-weight: var(--ds-typography-body-fontWeight);
  line-height: var(--ds-typography-body-lineHeight);
}

h1 {
  font-size: var(--ds-typography-heading-2-fontSize);
  font-weight: var(--ds-typography-heading-2-fontWeight);
}
```

## Customization

1. Edit `tokens/typography.yaml` to change font families, sizes, weights, or line heights
2. Update `tokens/scales.yaml` to change the modular scale ratio
3. Run `pnpm build` to regenerate tokens
4. Refresh your browser — tokens are immediately updated

## Output Formats

Artx supports multiple output formats. Update `artx.config.yaml`:

```yaml
formats: [css, scss, js, json]  # Generate in all formats
```

- **CSS** — Custom properties for styling
- **SCSS** — Variables and mixins for Sass projects
- **JavaScript** — ES modules with TypeScript definitions
- **JSON** — DTCG canonical token format

## Learn More

- [Artx Documentation](https://github.com/raynd/artx)
- [DTCG Specification](https://www.designtokens.org/)
- [Design Tokens Guide](https://www.designtokens.org/tr/2025.10/format/)

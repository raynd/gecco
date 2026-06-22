# Artx React Example

A React + TypeScript example showing how to use Artx to generate design tokens and create a component library.

## Setup

```bash
pnpm install
```

## Build Tokens & Types

```bash
pnpm build
```

This generates:
- `src/styles/tokens.css` — CSS custom properties
- `src/styles/tokens.js` — JavaScript/TypeScript exports

## Development

```bash
pnpm dev
```

Starts Vite dev server at `http://localhost:3000`

## Project Structure

```
├── artx.config.yaml         # Artx configuration
├── tokens/                  # Token sources (DTCG format)
│   ├── typography.yaml      # Typography definitions
│   ├── scales.yaml          # Modular scale presets
│   └── breakpoints.yaml     # Responsive breakpoints
├── src/
│   ├── components/
│   │   └── Typography.tsx   # Reusable typography components
│   ├── App.tsx              # Main app component
│   ├── App.css              # Styles using CSS variables
│   ├── main.tsx             # Entry point
│   └── styles/              # Generated output
│       ├── tokens.css       # CSS custom properties
│       └── tokens.js        # JS/TS exports
├── index.html               # HTML entry
├── vite.config.ts           # Vite configuration
└── tsconfig.json            # TypeScript configuration
```

## Creating Typography Components

Components in `src/components/Typography.tsx` use Artx-generated tokens:

```tsx
import './styles/tokens.css';

export function Heading({ level = 1, children }) {
  const Tag = `h${level}`;
  return (
    <Tag className={`ds-heading ds-heading-${level}`}>
      {children}
    </Tag>
  );
}
```

Styles in `src/App.css` reference CSS variables:

```css
.ds-heading-2 {
  font-size: var(--ds-typography-heading-2-fontSize);
  font-weight: var(--ds-typography-heading-2-fontWeight);
  line-height: var(--ds-typography-heading-2-lineHeight);
}
```

## Using Tokens

### In CSS

```css
h1 {
  font-size: var(--ds-typography-heading-2-fontSize);
  font-weight: var(--ds-typography-heading-2-fontWeight);
}
```

### In TypeScript/JavaScript

Enable JavaScript output in `artx.config.yaml`:

```yaml
formats: [css, js]
```

Then import:

```tsx
import tokens from './styles/tokens.js';

console.log(tokens);  // All token data
```

## Customization

1. Edit `tokens/typography.yaml` to change token values
2. Run `pnpm build` to regenerate CSS and JS exports
3. Components automatically use new values

## Output Formats

Artx supports multiple output formats:

```yaml
formats: [css, scss, js, json]
```

- **CSS** — Custom properties for styling
- **SCSS** — Variables and mixins for preprocessing
- **JavaScript** — Typed exports for programmatic use
- **JSON** — DTCG canonical token format

## Learn More

- [Artx Documentation](https://github.com/raynd/artx)
- [DTCG Specification](https://www.designtokens.org/)
- [React Documentation](https://react.dev)

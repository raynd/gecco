# @artx/typography-scale-major-third

Major Third (`1.25`) modular scale preset for Artx.

## Installation

```bash
pnpm add @artx/typography-scale-major-third
```

```bash
npm install @artx/typography-scale-major-third
```

```bash
yarn add @artx/typography-scale-major-third
```

## JavaScript / TypeScript Usage

```js
import scale, {
  description,
  name,
  ratio,
} from '@artx/typography-scale-major-third';

console.log(name); // 'major-third'
console.log(ratio); // 1.25
console.log(description);
console.log(scale);
```

## DTCG JSON Import

```js
import tokens from '@artx/typography-scale-major-third/tokens.json' with {
  type: 'json',
};

console.log(tokens.scale['major-third'].$value); // 1.25
```

## Artx Config Reference

```yaml
settings:
  prefix: ds
  output: ./build

domains:
  typography:
    source:
      type: yaml
      config: ./tokens/typography.yaml
      scales: ./node_modules/@artx/typography-scale-major-third/tokens.yaml
      breakpoints: ./tokens/breakpoints.yaml
    output:
      directory: typography
      filename: tokens
      formats: [css, scss, js, json]
    naming:
      static: '{prefix}-type-{name}-{property}-{viewport}'
      working: '{prefix}-type-{name}-{property}'
    subject: type
```

## Scale Details

| Property | Value |
| --- | --- |
| Name | `major-third` |
| Ratio | `1.25` |
| Category | Classic typographic modular scale |
| Description | Balanced contrast suitable for most designs |

## Size Progression (`base = 1rem`)

| Step | Formula | Size (rem) | Size (px) |
| --- | --- | --- | --- |
| -2 | `1 × 1.25^-2` | `0.64rem` | `10.24px` |
| -1 | `1 × 1.25^-1` | `0.8rem` | `12.8px` |
| 0 | `1 × 1.25^0` | `1rem` | `16px` |
| 1 | `1 × 1.25^1` | `1.25rem` | `20px` |
| 2 | `1 × 1.25^2` | `1.5625rem` | `25px` |
| 3 | `1 × 1.25^3` | `1.9531rem` | `31.25px` |
| 4 | `1 × 1.25^4` | `2.4414rem` | `39.06px` |
| 5 | `1 × 1.25^5` | `3.0518rem` | `48.83px` |

## License

MIT

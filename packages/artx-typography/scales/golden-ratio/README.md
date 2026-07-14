# @artx/typography-scale-golden-ratio

Golden Ratio (`1.618`) modular scale preset for Artx.

## Installation

```bash
pnpm add @artx/typography-scale-golden-ratio
```

```bash
npm install @artx/typography-scale-golden-ratio
```

```bash
yarn add @artx/typography-scale-golden-ratio
```

## JavaScript / TypeScript Usage

```js
import scale, {
  description,
  name,
  ratio,
} from '@artx/typography-scale-golden-ratio';

console.log(name); // 'golden-ratio'
console.log(ratio); // 1.618
console.log(description);
console.log(scale);
```

## DTCG JSON Import

```js
import tokens from '@artx/typography-scale-golden-ratio/tokens.json' with {
  type: 'json',
};

console.log(tokens.scale['golden-ratio'].$value); // 1.618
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
      scales: ./node_modules/@artx/typography-scale-golden-ratio/tokens.yaml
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
| Name | `golden-ratio` |
| Ratio | `1.618` |
| Musical Interval | ~10 semitones |
| Description | Divine proportion found in nature and design |

## Size Progression (`base = 1rem`)

| Step | Formula | Size (rem) | Size (px) |
| --- | --- | --- | --- |
| -2 | `1 × 1.618^-2` | `0.3820rem` | `6.11px` |
| -1 | `1 × 1.618^-1` | `0.6180rem` | `9.89px` |
| 0 | `1 × 1.618^0` | `1.0000rem` | `16.00px` |
| 1 | `1 × 1.618^1` | `1.6180rem` | `25.89px` |
| 2 | `1 × 1.618^2` | `2.6179rem` | `41.89px` |
| 3 | `1 × 1.618^3` | `4.2358rem` | `67.77px` |
| 4 | `1 × 1.618^4` | `6.8535rem` | `109.66px` |
| 5 | `1 × 1.618^5` | `11.0890rem` | `177.42px` |

## License

MIT

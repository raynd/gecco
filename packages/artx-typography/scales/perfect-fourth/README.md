# @artx/typography-scale-perfect-fourth

Perfect Fourth (`1.333`) modular scale preset for Artx.

## Installation

```bash
pnpm add @artx/typography-scale-perfect-fourth
```

```bash
npm install @artx/typography-scale-perfect-fourth
```

```bash
yarn add @artx/typography-scale-perfect-fourth
```

## JavaScript / TypeScript Usage

```js
import scale, {
  description,
  name,
  ratio,
} from '@artx/typography-scale-perfect-fourth';

console.log(name); // 'perfect-fourth'
console.log(ratio); // 1.333
console.log(description);
console.log(scale);
```

## DTCG JSON Import

```js
import tokens from '@artx/typography-scale-perfect-fourth/tokens.json' with {
  type: 'json',
};

console.log(tokens.scale['perfect-fourth'].$value); // 1.333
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
      scales: ./node_modules/@artx/typography-scale-perfect-fourth/tokens.yaml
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
| Name | `perfect-fourth` |
| Ratio | `1.333` |
| Musical Interval | 5 semitones |
| Description | Harmonic ratio for strong contrast |

## Size Progression (`base = 1rem`)

| Step | Formula | Size (rem) | Size (px) |
| --- | --- | --- | --- |
| -2 | `1 × 1.333^-2` | `0.5628rem` | `9.00px` |
| -1 | `1 × 1.333^-1` | `0.7502rem` | `12.00px` |
| 0 | `1 × 1.333^0` | `1.0000rem` | `16.00px` |
| 1 | `1 × 1.333^1` | `1.3330rem` | `21.33px` |
| 2 | `1 × 1.333^2` | `1.7769rem` | `28.43px` |
| 3 | `1 × 1.333^3` | `2.3686rem` | `37.90px` |
| 4 | `1 × 1.333^4` | `3.1573rem` | `50.52px` |
| 5 | `1 × 1.333^5` | `4.2087rem` | `67.34px` |

## License

MIT

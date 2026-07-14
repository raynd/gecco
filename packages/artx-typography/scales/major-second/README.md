# @artx/typography-scale-major-second

Major Second (`1.125`) modular scale preset for Artx.

## Installation

```bash
pnpm add @artx/typography-scale-major-second
```

```bash
npm install @artx/typography-scale-major-second
```

```bash
yarn add @artx/typography-scale-major-second
```

## JavaScript / TypeScript Usage

```js
import scale, {
  description,
  name,
  ratio,
} from '@artx/typography-scale-major-second';

console.log(name); // 'major-second'
console.log(ratio); // 1.125
console.log(description);
console.log(scale);
```

## DTCG JSON Import

```js
import tokens from '@artx/typography-scale-major-second/tokens.json' with {
  type: 'json',
};

console.log(tokens.scale['major-second'].$value); // 1.125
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
      scales: ./node_modules/@artx/typography-scale-major-second/tokens.yaml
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
| Name | `major-second` |
| Ratio | `1.125` |
| Musical Interval | 2 semitones |
| Description | Musical interval providing balanced contrast |

## Size Progression (`base = 1rem`)

| Step | Formula | Size (rem) | Size (px) |
| --- | --- | --- | --- |
| -2 | `1 × 1.125^-2` | `0.7901rem` | `12.64px` |
| -1 | `1 × 1.125^-1` | `0.8889rem` | `14.22px` |
| 0 | `1 × 1.125^0` | `1.0000rem` | `16.00px` |
| 1 | `1 × 1.125^1` | `1.1250rem` | `18.00px` |
| 2 | `1 × 1.125^2` | `1.2656rem` | `20.25px` |
| 3 | `1 × 1.125^3` | `1.4238rem` | `22.78px` |
| 4 | `1 × 1.125^4` | `1.6018rem` | `25.63px` |
| 5 | `1 × 1.125^5` | `1.8020rem` | `28.83px` |

## License

MIT

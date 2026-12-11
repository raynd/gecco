# @gecco/typography-scale-golden-ratio

Golden Ratio (`1.618`) modular scale preset for Gecco.

## Installation

```bash
pnpm add @gecco/typography-scale-golden-ratio
```

```bash
npm install @gecco/typography-scale-golden-ratio
```

```bash
yarn add @gecco/typography-scale-golden-ratio
```

## JavaScript / TypeScript Usage

```js
import scale, {
  description,
  name,
  ratio,
} from '@gecco/typography-scale-golden-ratio';

console.log(name); // 'golden-ratio'
console.log(ratio); // 1.618
console.log(description);
console.log(scale);
```

## Scale Ratio (DTCG JSON)

```js
import scaleTokens from '@gecco/typography-scale-golden-ratio/scale.json' with {
  type: 'json',
};

console.log(scaleTokens.scale['golden-ratio'].$value); // 1.618
```

## Gecco Config Reference

```yaml
settings:
  prefix: ds
  output: ./build

domains:
  typography:
    source:
      type: yaml
      config: ./tokens/typography.yaml
      scales: ./node_modules/@gecco/typography-scale-golden-ratio/scale.json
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

## Responsive Typography (DTCG resolver)

This preset also ships a **DTCG 2025.10 resolver** set under `tokens/` — the
standards-based, file/mode approach to responsive typography (the DTCG-recommended
alternative to embedding responsive logic in a token value or an `$extensions`
block). It provides a mobile-first base plus one font-size override file per
viewport (`vps` → `vpxxl`), all pre-scaled from the Golden Ratio ratio.

```
tokens/
├── typography.resolver.json      # DTCG resolver document (sets + viewport modifier)
├── typography.vp-0-base.json     # vps  — base (font-size + line-height)
├── typography.vp-1-xs.json       # vpxs — font-size override
├── typography.vp-2-md.json       # vpm
├── typography.vp-3-l.json        # vpl
├── typography.vp-4-xl.json       # vpxl
└── typography.vp-5-xxl.json      # vpxxl
```

Point an Gecco `file` source at the resolver — Gecco composes the files into
per-viewport CSS custom properties wrapped in media queries. Context keys
(`vps/vpxs/vpm/vpl/vpxl/vpxxl`) map to your own `breakpoints` file.

```yaml
domains:
  typography:
    source:
      type: file
      resolver: ./node_modules/@gecco/typography-scale-golden-ratio/tokens/typography.resolver.json
      viewport_modifier: viewport
      breakpoints: ./tokens/breakpoints.json
    output:
      directory: typography
      filename: typography
      formats: [css, manifest]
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

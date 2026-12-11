# @gecco/typography-scale-perfect-fifth

Perfect Fifth (`1.500`) modular scale preset for Gecco.

## Installation

```bash
pnpm add @gecco/typography-scale-perfect-fifth
```

```bash
npm install @gecco/typography-scale-perfect-fifth
```

```bash
yarn add @gecco/typography-scale-perfect-fifth
```

## JavaScript / TypeScript Usage

```js
import scale, {
  description,
  name,
  ratio,
} from '@gecco/typography-scale-perfect-fifth';

console.log(name); // 'perfect-fifth'
console.log(ratio); // 1.5
console.log(description);
console.log(scale);
```

## Scale Ratio (DTCG JSON)

```js
import scaleTokens from '@gecco/typography-scale-perfect-fifth/scale.json' with {
  type: 'json',
};

console.log(scaleTokens.scale['perfect-fifth'].$value); // 1.5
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
      scales: ./node_modules/@gecco/typography-scale-perfect-fifth/scale.json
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
viewport (`vps` → `vpxxl`), all pre-scaled from the Perfect Fifth ratio.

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
      resolver: ./node_modules/@gecco/typography-scale-perfect-fifth/tokens/typography.resolver.json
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
| Name | `perfect-fifth` |
| Ratio | `1.5` |
| Musical Interval | 7 semitones |
| Description | Powerful consonant interval |

## Size Progression (`base = 1rem`)

| Step | Formula | Size (rem) | Size (px) |
| --- | --- | --- | --- |
| -2 | `1 × 1.500^-2` | `0.4444rem` | `7.11px` |
| -1 | `1 × 1.500^-1` | `0.6667rem` | `10.67px` |
| 0 | `1 × 1.500^0` | `1.0000rem` | `16.00px` |
| 1 | `1 × 1.500^1` | `1.5000rem` | `24.00px` |
| 2 | `1 × 1.500^2` | `2.2500rem` | `36.00px` |
| 3 | `1 × 1.500^3` | `3.3750rem` | `54.00px` |
| 4 | `1 × 1.500^4` | `5.0625rem` | `81.00px` |
| 5 | `1 × 1.500^5` | `7.5938rem` | `121.50px` |

## License

MIT

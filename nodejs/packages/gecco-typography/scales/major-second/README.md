# @gecco/typography-scale-major-second

Major Second (`1.125`) modular scale preset for Gecco.

## Installation

```bash
pnpm add @gecco/typography-scale-major-second
```

```bash
npm install @gecco/typography-scale-major-second
```

```bash
yarn add @gecco/typography-scale-major-second
```

## JavaScript / TypeScript Usage

```js
import scale, {
  description,
  name,
  ratio,
} from '@gecco/typography-scale-major-second';

console.log(name); // 'major-second'
console.log(ratio); // 1.125
console.log(description);
console.log(scale);
```

## Scale Ratio (DTCG JSON)

```js
import scaleTokens from '@gecco/typography-scale-major-second/scale.json' with {
  type: 'json',
};

console.log(scaleTokens.scale['major-second'].$value); // 1.125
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
      scales: ./node_modules/@gecco/typography-scale-major-second/scale.json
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
viewport (`vps` → `vpxxl`), all pre-scaled from the Major Second ratio.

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
      resolver: ./node_modules/@gecco/typography-scale-major-second/tokens/typography.resolver.json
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

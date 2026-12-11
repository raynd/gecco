# @gecco/typography-scale-augmented-fourth

Augmented Fourth (`1.414`) modular scale preset for Gecco.

## Installation

```bash
pnpm add @gecco/typography-scale-augmented-fourth
```

```bash
npm install @gecco/typography-scale-augmented-fourth
```

```bash
yarn add @gecco/typography-scale-augmented-fourth
```

## JavaScript / TypeScript Usage

```js
import scale, {
  description,
  name,
  ratio,
} from '@gecco/typography-scale-augmented-fourth';

console.log(name); // 'augmented-fourth'
console.log(ratio); // 1.414
console.log(description);
console.log(scale);
```

## Scale Ratio (DTCG JSON)

```js
import scaleTokens from '@gecco/typography-scale-augmented-fourth/scale.json' with {
  type: 'json',
};

console.log(scaleTokens.scale['augmented-fourth'].$value); // 1.414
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
      scales: ./node_modules/@gecco/typography-scale-augmented-fourth/scale.json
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
viewport (`vps` → `vpxxl`), all pre-scaled from the Augmented Fourth ratio.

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
      resolver: ./node_modules/@gecco/typography-scale-augmented-fourth/tokens/typography.resolver.json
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
| Name | `augmented-fourth` |
| Ratio | `1.414` |
| Musical Interval | 6 semitones |
| Description | Square root of 2 — mathematically elegant |

## Size Progression (`base = 1rem`)

| Step | Formula | Size (rem) | Size (px) |
| --- | --- | --- | --- |
| -2 | `1 × 1.414^-2` | `0.5002rem` | `8.00px` |
| -1 | `1 × 1.414^-1` | `0.7072rem` | `11.32px` |
| 0 | `1 × 1.414^0` | `1.0000rem` | `16.00px` |
| 1 | `1 × 1.414^1` | `1.4140rem` | `22.62px` |
| 2 | `1 × 1.414^2` | `1.9994rem` | `31.99px` |
| 3 | `1 × 1.414^3` | `2.8271rem` | `45.23px` |
| 4 | `1 × 1.414^4` | `3.9976rem` | `63.96px` |
| 5 | `1 × 1.414^5` | `5.6526rem` | `90.44px` |

## License

MIT

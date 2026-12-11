# @gecco/typography-scale-perfect-fourth

Perfect Fourth (`1.333`) modular scale preset for Gecco.

## Installation

```bash
pnpm add @gecco/typography-scale-perfect-fourth
```

```bash
npm install @gecco/typography-scale-perfect-fourth
```

```bash
yarn add @gecco/typography-scale-perfect-fourth
```

## JavaScript / TypeScript Usage

```js
import scale, {
  description,
  name,
  ratio,
} from '@gecco/typography-scale-perfect-fourth';

console.log(name); // 'perfect-fourth'
console.log(ratio); // 1.333
console.log(description);
console.log(scale);
```

## Scale Ratio (DTCG JSON)

```js
import scaleTokens from '@gecco/typography-scale-perfect-fourth/scale.json' with {
  type: 'json',
};

console.log(scaleTokens.scale['perfect-fourth'].$value); // 1.333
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
      scales: ./node_modules/@gecco/typography-scale-perfect-fourth/scale.json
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
viewport (`vps` → `vpxxl`), all pre-scaled from the Perfect Fourth ratio.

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
      resolver: ./node_modules/@gecco/typography-scale-perfect-fourth/tokens/typography.resolver.json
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

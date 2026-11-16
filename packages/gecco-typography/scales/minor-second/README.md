# @gecco/typography-scale-minor-second

Minor Second (`1.067`) modular scale preset for Gecco.

## Installation

```bash
pnpm add @gecco/typography-scale-minor-second
```

```bash
npm install @gecco/typography-scale-minor-second
```

```bash
yarn add @gecco/typography-scale-minor-second
```

## JavaScript / TypeScript Usage

```js
import scale, {
  description,
  name,
  ratio,
} from '@gecco/typography-scale-minor-second';

console.log(name); // 'minor-second'
console.log(ratio); // 1.067
console.log(description);
console.log(scale);
```

## Scale Ratio (DTCG JSON)

```js
import scaleTokens from '@gecco/typography-scale-minor-second/scale.json' with {
  type: 'json',
};

console.log(scaleTokens.scale['minor-second'].$value); // 1.067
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
      scales: ./node_modules/@gecco/typography-scale-minor-second/scale.json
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
viewport (`vps` → `vpxxl`), all pre-scaled from the Minor Second ratio.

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
      resolver: ./node_modules/@gecco/typography-scale-minor-second/tokens/typography.resolver.json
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
| Name | `minor-second` |
| Ratio | `1.067` |
| Musical Interval | 16 semitones |
| Description | Subtle progression for refined typographic hierarchies |

## Size Progression (`base = 1rem`)

| Step | Formula | Size (rem) | Size (px) |
| --- | --- | --- | --- |
| -2 | `1 × 1.067^-2` | `0.8784rem` | `14.05px` |
| -1 | `1 × 1.067^-1` | `0.9372rem` | `15.00px` |
| 0 | `1 × 1.067^0` | `1.0000rem` | `16.00px` |
| 1 | `1 × 1.067^1` | `1.0670rem` | `17.07px` |
| 2 | `1 × 1.067^2` | `1.1385rem` | `18.22px` |
| 3 | `1 × 1.067^3` | `1.2148rem` | `19.44px` |
| 4 | `1 × 1.067^4` | `1.2962rem` | `20.74px` |
| 5 | `1 × 1.067^5` | `1.3830rem` | `22.13px` |

## License

MIT

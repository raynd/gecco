# @gecco/typography-scale-minor-third

Minor Third (`1.200`) modular scale preset for Gecco.

## Installation

```bash
pnpm add @gecco/typography-scale-minor-third
```

```bash
npm install @gecco/typography-scale-minor-third
```

```bash
yarn add @gecco/typography-scale-minor-third
```

## JavaScript / TypeScript Usage

```js
import scale, {
  description,
  name,
  ratio,
} from '@gecco/typography-scale-minor-third';

console.log(name); // 'minor-third'
console.log(ratio); // 1.2
console.log(description);
console.log(scale);
```

## Scale Ratio (DTCG JSON)

```js
import scaleTokens from '@gecco/typography-scale-minor-third/scale.json' with {
  type: 'json',
};

console.log(scaleTokens.scale['minor-third'].$value); // 1.2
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
      scales: ./node_modules/@gecco/typography-scale-minor-third/scale.json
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
viewport (`vps` → `vpxxl`), all pre-scaled from the Minor Third ratio.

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
      resolver: ./node_modules/@gecco/typography-scale-minor-third/tokens/typography.resolver.json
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
| Name | `minor-third` |
| Ratio | `1.2` |
| Musical Interval | 3 semitones |
| Description | Common interval in music and design |

## Size Progression (`base = 1rem`)

| Step | Formula | Size (rem) | Size (px) |
| --- | --- | --- | --- |
| -2 | `1 × 1.200^-2` | `0.6944rem` | `11.11px` |
| -1 | `1 × 1.200^-1` | `0.8333rem` | `13.33px` |
| 0 | `1 × 1.200^0` | `1.0000rem` | `16.00px` |
| 1 | `1 × 1.200^1` | `1.2000rem` | `19.20px` |
| 2 | `1 × 1.200^2` | `1.4400rem` | `23.04px` |
| 3 | `1 × 1.200^3` | `1.7280rem` | `27.65px` |
| 4 | `1 × 1.200^4` | `2.0736rem` | `33.18px` |
| 5 | `1 × 1.200^5` | `2.4883rem` | `39.81px` |

## License

MIT

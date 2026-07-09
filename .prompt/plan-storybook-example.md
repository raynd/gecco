# Plan — Artx Storybook Example

> **Status:** Planning — v3 (revised 2026-07-09)
> **Goal:** Build a professional, solid-foundation example that demonstrates the full artx ecosystem
> for generating design system tokens. Not a quick demo — a reference implementation.

---

## 1. Framing

This storybook is **not** a finished product. It is a **living reference implementation**:
- Shows artx generating the design system foundation in seconds from presets
- Demonstrates that the same pipeline works regardless of the token source
- Is agnostic to the final "frontend component environment" (Storybook is one consumer, not the target)
- Is the foundation for the future automated Figma → code workflow

**Critical architectural boundary:**
The manifest is the **output** of the artx pipeline. It is produced from `ProcessedTokens`,
which is already source-agnostic. It does not matter whether the `TokenRegistry` was produced
by `artx-parser` reading a DTCG JSON file, by `artx-generator` computing a scale preset, or by
a future Figma inbound adapter, API bridge, or any other `TokenSource` implementation.
The manifest renderer never sees the original source format.

The inbound adapter question — DTCG transformer vs Figma-specific adapter vs generic schema
transformer — is a **separate epic** and does not affect the manifest schema or this work.

The work is split into two parallel tracks:
- **Track A — artx-core**: new `renderer-manifest` Rust crate (part of the artx ecosystem)
- **Track B — Storybook example**: upgraded, refactored, consumes Track A output

---

## 2. Confirmed decisions

| Decision | Choice |
|---|---|
| Token source in example | JSON (DTCG) — one valid inbound adapter; YAML→JSON via `artx convert` |
| Story data source | Rich JSON manifest produced by a new artx Rust renderer crate |
| Manifest producer | `crates/renderer/manifest` — new `TokenRenderer` impl in artx-core |
| Manifest format | Versioned, domain-agnostic, Storybook-independent |
| Storybook version | 8.x latest |
| React version | 19.x |
| Node engine | >=24.0.0 |
| Typography preset | Golden ratio (φ = 1.618) |
| Color preset | Modern luxury (see §5.3) |
| Font | Inter (variable font) — remove all Colliers/brand-specific assets |
| Framework agnosticism | Manifest format must work for Storybook, Docusaurus, custom UIs, etc. |
| "How it works" story | Yes — pipeline visualization story included |
| Runtime theme switch | Out of scope for this epic; architecture should not block it |

---

## 3. Architecture overview

```
ANY inbound adapter (implements TokenSource port)
        │
        │  examples of today / future:
        │  ├── artx-parser    DTCG JSON/YAML files  ← used in this example
        │  ├── artx-generator scale/typography presets
        │  ├── (future) figma-adapter   Figma API tokens
        │  └── (future) api-adapter     remote token registry
        │
        ▼  TokenRegistry (source-agnostic from here on)
┌─────────────────────┐
│  artx-core          │
│  resolve → evaluate │
│  domain handlers    │
└──────────┬──────────┘
           │  ProcessedTokens + RenderContext
           │  (no knowledge of original source format)
     ┌─────┼──────┬────────┐
     ▼     ▼      ▼        ▼
  css    scss    js    manifest   ← renderer-manifest (new — Track A)
     │                    │
     │          tokens.manifest.json
     │                    │
     └─────────┬──────────┘
               ▼
       ANY consumer (agnostic)
       ├── Storybook (this example)
       ├── (future) Docusaurus
       ├── (future) custom design system portal
       └── (future) IDE plugin
```

The manifest JSON is the **only data contract** between artx and any downstream consumer.
Consumers (Storybook, documentation sites, IDEs) never read source token files, config, or CSS.
The manifest is the stable, versioned boundary.

---

## 4. Track A — `renderer-manifest` Rust crate

### 4.1 What it is

A new crate at `packages/artx-cli/crates/renderer/manifest/` that implements
`TokenRenderer` (the existing outbound port in `artx-core`) and produces a rich,
versioned JSON manifest file.

**Key principle:** The manifest is **not** Storybook-specific and is **not** DTCG-specific.
It is the outbound representation of `ProcessedTokens` — a general-purpose, versioned,
structured format suitable for any documentation, visual testing, component library, or
tooling environment that needs structured token data.

The renderer receives `ProcessedTokens` — it has no awareness of how those tokens were
originally sourced. The same manifest is produced whether tokens came from a DTCG file,
a scale generator preset, a Figma API adapter, or any other `TokenSource` implementation.
This is the hexagonal boundary: inbound adapters are fully decoupled from outbound renderers.

### 4.2 Manifest schema (versioned)

```json
{
  "$schema": "https://artx.dev/schemas/manifest/v1.json",
  "version": "1",
  "generatedAt": "2026-07-09T16:00:00Z",
  "artxVersion": "0.9.0",
  "domain": "typography",
  "prefix": "ds",
  "subject": "type",
  "scale": {
    "name": "golden-ratio",
    "ratio": 1.618,
    "base": "1rem",
    "baseUnit": "rem"
  },
  "viewports": [
    { "name": "vpxs", "minWidth": "0px" },
    { "name": "vps",  "minWidth": "320px" },
    { "name": "vpm",  "minWidth": "670px" },
    { "name": "vpl",  "minWidth": "1020px" },
    { "name": "vpxl", "minWidth": "1280px" },
    { "name": "vpxxl","minWidth": "1680px" }
  ],
  "groups": [
    {
      "name": "heading",
      "tokens": [
        {
          "name": "h1",
          "description": "Primary heading",
          "step": 5,
          "cssVar": "--ds-type-h1",
          "properties": {
            "font-size": {
              "cssVar": "--ds-type-h1-font-size",
              "values": {
                "vpxs": { "value": "3.236rem", "px": "51.78px" },
                "vpm":  { "value": "4.236rem", "px": "67.78px" }
              }
            },
            "line-height": {
              "cssVar": "--ds-type-h1-line-height",
              "values": {
                "vpxs": { "value": "1.2", "px": null }
              }
            },
            "font-family": {
              "cssVar": null,
              "values": {
                "vpxs": { "value": "Inter, sans-serif", "px": null }
              }
            },
            "font-weight": {
              "cssVar": null,
              "values": {
                "vpxs": { "value": "300", "px": null }
              }
            }
          }
        }
      ]
    }
  ]
}
```

**Schema notes:**
- `version` field enables forward-compatible consumers
- `scale` is optional (not all domains have a scale)
- `groups` enables logical grouping within a domain (headings, body, ui)
- `properties` is a map — any CSS property can be a key
- `values` per viewport — missing viewports inherit from the previous (mobile-first cascade)
- `px` is a pre-computed convenience value (null for unitless values)
- `cssVar` is null if no CSS variable is generated for that property

### 4.3 Crate implementation plan

**File:** `packages/artx-cli/crates/renderer/manifest/src/lib.rs`

```rust
pub struct ManifestRenderer;

impl TokenRenderer for ManifestRenderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        let manifest = build_manifest(tokens, naming, context)?;
        serde_json::to_string_pretty(&manifest)
            .context("Failed to serialize manifest")
    }

    fn extension(&self) -> &str { "manifest.json" }
    fn output_subdir(&self) -> &str { "manifest" }
}
```

**Key structs (in `manifest/src/schema.rs`):**
- `Manifest` — top-level versioned envelope
- `ManifestScale` — scale metadata (ratio, base, name)
- `ManifestViewport` — name + min-width
- `ManifestGroup` — named group of tokens
- `ManifestToken` — individual token with all property values
- `ManifestProperty` — per-property viewport value map
- `ManifestValue` — `{ value: String, px: Option<String> }`

All structs derive `Serialize` (output only — manifest is not a source format).

### 4.4 Data sources inside the renderer

The renderer has access to:
- `ProcessedTokens.registry` — all `ResolvedToken`s (path, value, scope, description)
- `ProcessedTokens.metadata` — scale_ratio, viewports, font_families, etc.
- `RenderContext.viewports` — ordered viewport names
- `RenderContext.breakpoints` — viewport → min-width map
- `RenderContext.prefix / subject`
- `TokenNaming` — naming convention for CSS var names

**Group extraction strategy:** Group tokens by the first path segment (e.g., `heading.h1.vpm.font-size`
→ group `heading`, token `h1`). This matches the DTCG hierarchy.

### 4.5 Workspace integration

Add to `packages/artx-cli/Cargo.toml`:
```toml
members = [
    ...
    "crates/renderer/manifest",
]
```

Add to `packages/artx-cli/crates/cli/Cargo.toml`:
```toml
[dependencies]
renderer-manifest = { path = "../renderer/manifest" }
```

Wire into `handlers.rs` so `format: "manifest"` triggers `ManifestRenderer`.

### 4.6 CLI output config

In `artx.config.yaml`:
```yaml
output:
  paths:
    css:      ./build/typography/tokens.css
    manifest: ./build/typography/tokens.manifest.json
```

---

## 5. Track B — Storybook example refactor

### 5.1 Dependency upgrade

| Package | Current | Target |
|---|---|---|
| storybook + all @storybook/* | 7.3.2 | 8.x latest |
| vite | 4.4.5 | 6.x |
| @vitejs/plugin-react-swc | 3.3.2 | 4.x |
| react / react-dom | 18.2.0 | 19.x |
| @types/react / @types/react-dom | 18.x | 19.x |
| typescript | 5.0.2 | 5.7+ |
| sass | 1.64.1 | 1.80+ |
| eslint | 8.x | 9.x flat config |
| @modyfi/vite-plugin-yaml | 1.0.4 | keep (for dev data imports) |
| node-sass-yaml-importer | 7.0.0 | **remove** |
| @storybook/testing-library | 0.2.0 | **remove** → `@storybook/test` built-in |
| @storybook/addon-mdx-gfm | 7.3.2 | **remove** (built-in SB8) |
| engines.node | >=18.16.0 | >=24.0.0 |
| package manager | npm | pnpm (align with monorepo) |

Storybook 8 API changes:
- `actions.argTypesRegex` removed → use `fn()` from `@storybook/test`
- `autodocs: 'tag'` → `autodocs: true`
- `@storybook/addon-mdx-gfm` included by default

### 5.2 Remove Stylite — complete removal checklist

- [ ] Delete `.stylite/` directory
- [ ] Remove `node-sass-yaml-importer` from package.json
- [ ] Remove all `@forward '.stylite/...'` from SCSS
- [ ] Remove all `@use '.stylite/...'` from SCSS
- [ ] Remove YAML data props from story files
- [ ] Delete any remaining Colliers-specific: logos, brand colors, fonts
- [ ] Remove `@merkle-open/prettier-config` (external brand dependency)

### 5.3 Token files (DTCG JSON)

Located at `examples/storybook/tokens/` — JSON format only.

**breakpoints.json:**
```json
{
  "breakpoint": {
    "vpxs": { "$type": "dimension", "$value": { "value": 0,    "unit": "px" } },
    "vps":  { "$type": "dimension", "$value": { "value": 320,  "unit": "px" } },
    "vpm":  { "$type": "dimension", "$value": { "value": 670,  "unit": "px" } },
    "vpl":  { "$type": "dimension", "$value": { "value": 1020, "unit": "px" } },
    "vpxl": { "$type": "dimension", "$value": { "value": 1280, "unit": "px" } },
    "vpxxl":{ "$type": "dimension", "$value": { "value": 1680, "unit": "px" } }
  }
}
```

**typography.scales.json** (golden ratio):
```json
{
  "scale": {
    "golden-ratio": {
      "$type": "number",
      "$value": 1.618,
      "$description": "Golden ratio — classical harmonic proportion"
    }
  },
  "base": {
    "font-size": { "$type": "dimension", "$value": { "value": 1, "unit": "rem" } }
  }
}
```

**typography.tokens.json** (step-based, responsive):
Defines tokens for: `heading.h1` through `heading.h4`, `body.lead`, `body.default`,
`body.small`, `body.label`, `ui.button`, `ui.caption`, `ui.overline`.

**colors.tokens.json** — modern luxury palette:

Primary palette: deep indigo / midnight navy
```json
{
  "color": {
    "ink": {
      "950": { "$type": "color", "$value": "#0a0a14" },
      "900": { "$type": "color", "$value": "#12122a" },
      "800": { "$type": "color", "$value": "#1a1a40" },
      "700": { "$type": "color", "$value": "#252560" },
      "600": { "$type": "color", "$value": "#3333a0" },
      "500": { "$type": "color", "$value": "#4444cc" },
      "400": { "$type": "color", "$value": "#6666d9" },
      "300": { "$type": "color", "$value": "#8888e6" },
      "200": { "$type": "color", "$value": "#aaaaee" },
      "100": { "$type": "color", "$value": "#d4d4f7" },
      "50":  { "$type": "color", "$value": "#f0f0fc" }
    },
    "gold": {
      "700": { "$type": "color", "$value": "#5c4800" },
      "600": { "$type": "color", "$value": "#8a6b00" },
      "500": { "$type": "color", "$value": "#c4970a" },
      "400": { "$type": "color", "$value": "#d4a820" },
      "300": { "$type": "color", "$value": "#e2bc4a" },
      "200": { "$type": "color", "$value": "#efd07a" },
      "100": { "$type": "color", "$value": "#f9eecc" }
    },
    "neutral": {
      "950": { "$type": "color", "$value": "#0d0d0f" },
      "900": { "$type": "color", "$value": "#1a1a1e" },
      "800": { "$type": "color", "$value": "#2a2a30" },
      "700": { "$type": "color", "$value": "#3f3f48" },
      "600": { "$type": "color", "$value": "#5a5a66" },
      "500": { "$type": "color", "$value": "#7a7a88" },
      "400": { "$type": "color", "$value": "#9e9eac" },
      "300": { "$type": "color", "$value": "#c2c2cc" },
      "200": { "$type": "color", "$value": "#dddde4" },
      "100": { "$type": "color", "$value": "#f0f0f4" },
      "50":  { "$type": "color", "$value": "#fafafc" }
    },
    "semantic": {
      "error":   { "$type": "color", "$value": "{color.error-red.500}" },
      "warning": { "$type": "color", "$value": "{color.amber.500}" },
      "success": { "$type": "color", "$value": "{color.green.500}" },
      "info":    { "$type": "color", "$value": "{color.ink.500}" }
    }
  }
}
```

**spacing.tokens.json** — golden ratio scale with semantic aliases:
Steps: 2xs(2px) xs(4px) sm(8px) md(12px) lg(16px) xl(24px) 2xl(40px) 3xl(64px) 4xl(104px) ...
Responsive from lg upwards.

### 5.4 artx.config.yaml

```yaml
version: 1
settings:
  prefix: "ds"
  viewport_order: [vpxs, vps, vpm, vpl, vpxl, vpxxl]

domains:
  typography:
    source:
      type: file
      config:      ./tokens/typography.tokens.json
      scales:      ./tokens/typography.scales.json
      breakpoints: ./tokens/breakpoints.json
    output:
      paths:
        css:      ./build/typography/tokens.css
        json:     ./build/typography/tokens.json
        manifest: ./build/typography/tokens.manifest.json
    naming:
      static:  "{prefix}-type-{name}-{property}-{viewport}"
      working: "{prefix}-type-{name}-{property}"
    subject: type

  colors:
    source:
      type: file
      config: ./tokens/colors.tokens.json
    output:
      paths:
        css:      ./build/colors/tokens.css
        manifest: ./build/colors/tokens.manifest.json
    naming:
      static:  "{prefix}-color-{name}-{shade}"
      working: "{prefix}-color-{name}-{shade}"
    subject: color

  spacing:
    source:
      type: file
      config:      ./tokens/spacing.tokens.json
      breakpoints: ./tokens/breakpoints.json
    output:
      paths:
        css:      ./build/spacing/tokens.css
        manifest: ./build/spacing/tokens.manifest.json
    naming:
      static:  "{prefix}-space-{name}-{viewport}"
      working: "{prefix}-space-{name}"
    subject: space
```

### 5.5 CSS loading in Storybook

In `.storybook/preview.ts`:
```ts
// Generated by artx build — do not edit
import '../build/typography/tokens.css';
import '../build/colors/tokens.css';
import '../build/spacing/tokens.css';
```

No more `@packages/styles/index.scss` loading YAML via SCSS importer.

### 5.6 Story data pattern

All foundation stories import from the manifest:
```ts
import typographyManifest from '../../build/typography/tokens.manifest.json';
import colorsManifest from '../../build/colors/tokens.manifest.json';
import spacingManifest from '../../build/spacing/tokens.manifest.json';
```

Stories do **not** read CSS custom properties at runtime. All token data comes from the manifest.

**Important:** stories import `tokens.manifest.json` — they are not aware of whether that
manifest was produced from DTCG files, a generator preset, or any other source. If in the
future a Figma adapter or different inbound source produces the `TokenRegistry`, the manifest
output (and therefore the stories) stay completely unchanged.

---

## 6. Sophisticated story UI (Phase 4)

### 6.1 Typography — TypeSpecimen component

**Viewport selector tab bar** — switch between vpxs → vpxxl live.

**Metrics visualization overlay** on the specimen text:
```
  ╌╌╌╌ ascender line         (10% above cap)
  ████ cap-height line        (computed from font-size × 0.72 approx)
  The Quick Brown Fox         (actual text at computed size)
  ════ baseline               (zero reference)
  ╌╌╌╌ descender line        (-20% below baseline)
```
Implemented with absolute-positioned SVG lines overlaid on the text element.
Cap-height, x-height, and descender proportions are standard per font and can be
stored as constants in the Inter font config (Inter: cap ~0.72, x-height ~0.53).

**Scale ladder** — a small contextual strip below the specimen showing where this
token sits in the full scale:
```
  2xs  xs  sm [body] lg  xl  2xl  3xl  ← current highlighted
```

**Specification table** — rem + px per viewport, CSS var name, font-family, weight, letter-spacing.

**Component structure:**
```
TypeSpecimen
├── ViewportSelector        ← tab row
├── SpecimenText            ← text with SVG metric overlay
├── ScaleLadder             ← position in modular scale
└── SpecificationTable      ← collapsible
```

### 6.2 Colors — ColorPalette component

**Swatch card** per color:
- Large swatch block with gradient (95% swatch, 5% lighter tint preview)
- Hex value, HSL, RGB on hover/expand
- **WCAG contrast ratio badge** — pre-computed against #000 and #fff:
  `AA ✓ / AAA ✗` — color-coded
- CSS variable name: `--ds-color-ink-500`
- Click-to-copy behavior (hex / CSS var)

**Palette group** — one section per group (ink, gold, neutral, semantic):
- Header with group name and description
- Swatches in scale order (50 → 950)
- A horizontal contrast curve sparkline showing contrast ratio across the scale

**Dark canvas toggle** — flip the story background to show swatches on dark.

### 6.3 Spacing — SpacingScale component

**Scale overview** — all steps proportionally:
```
2xs ▏ 2px
xs  ██ 4px
sm  ████ 8px
md  ██████ 12px
lg  ████████ 16px    ← responsive below
xl  ████████████ 24px / 28px / 32px
```
A horizontal bar chart where bar width = actual pixel value.

**Responsive comparison row** — for responsive steps, show all viewport
values in a single row with colored bars side by side.

**Usage annotation** — for each step, a small inline preview:
- padding: box with the spacing as inner padding
- gap: two boxes separated by the spacing value
- margin: two stacked boxes separated by the spacing value

**Token info** — name, canonical scale step, semantic alias, CSS var, values.

### 6.4 "How it works" story — Pipeline

**Title:** Foundation / Pipeline

A static visualization story (MDX or React) showing the artx pipeline:

```
Input (DTCG JSON tokens)
   │
   ▼
artx-parser
   │  TokenRegistry
   ▼
artx-generator (scale presets)
   │
   ▼
artx-core resolver + expression engine
   │
   ▼
domain handlers (typography / colors / spacing)
   │  ProcessedTokens
   ├─▶ renderer-css     → tokens.css
   ├─▶ renderer-json    → tokens.json
   └─▶ renderer-manifest → tokens.manifest.json
                                │
                                ▼
                     Storybook / Documentation / IDE
```

Each box is a clickable node linking to the relevant artx docs page.
Show a "before" (raw DTCG token) and "after" (CSS custom property) comparison.
Show the generation time from the manifest's `generatedAt` field.

---

## 7. Existing component stories (non-foundation)

The BadgeKeyFacts, Buttons, Icon, Tooltip components are from the old Colliers project.

**Decision:** Replace with simple, clean, brand-neutral component examples that use artx tokens:
- `Button` — primary/secondary/ghost, uses `--ds-type-ui-button`, `--ds-space-lg`, `--ds-color-ink-*`
- `Card` — simple content card, demonstrates spacing + typography tokens together
- `Badge` — small UI element, demonstrates color + spacing

These are minimal components — their purpose is to show tokens being consumed, not complex
component logic.

---

## 8. YAML → JSON: existing converter capability

The `artx convert` command already handles YAML ↔ JSON conversion:
```sh
artx convert tokens.yaml tokens.json    # YAML → JSON
artx convert tokens.json tokens.yaml    # JSON → YAML
```

**Important:** there is no separate converter crate. The conversion lives in
`crates/cli/src/commands/convert.rs` and uses `serde_yaml` + `serde_json` directly
via the `TokenRegistry` (which implements `Serialize`/`Deserialize`).

For the storybook example, all token files are authored directly in JSON (DTCG format).
YAML conversion is available as a developer convenience but is not part of the build pipeline.

---

## 9. File structure (final state)

```
packages/artx-cli/
└── crates/
    └── renderer/
        ├── css/         (existing)
        ├── scss/        (existing)
        ├── js/          (existing)
        ├── json/        (existing)
        └── manifest/    ← NEW (Track A)
            ├── Cargo.toml
            └── src/
                ├── lib.rs       ← ManifestRenderer (impl TokenRenderer)
                └── schema.rs    ← Manifest, ManifestGroup, ManifestToken, ...

examples/storybook/
├── artx.config.yaml               ← new
├── tokens/                        ← new (DTCG JSON)
│   ├── breakpoints.json
│   ├── typography.tokens.json
│   ├── typography.scales.json
│   ├── colors.tokens.json
│   └── spacing.tokens.json
├── build/                         ← gitignored; artx output
│   ├── typography/
│   │   ├── tokens.css
│   │   ├── tokens.json
│   │   └── tokens.manifest.json
│   ├── colors/
│   │   ├── tokens.css
│   │   └── tokens.manifest.json
│   └── spacing/
│       ├── tokens.css
│       └── tokens.manifest.json
├── package.json                   ← upgraded; pnpm; no Colliers deps
├── .storybook/
│   ├── main.ts                    ← SB8
│   ├── preview.ts                 ← imports build/ CSS; SB8 API
│   └── theme.ts                   ← neutral artx theme (no brand)
├── packages/
│   ├── styles/
│   │   └── index.scss             ← minimal reset only; no YAML SCSS imports
│   └── components/
│       ├── Foundation/
│       │   ├── Typography.stories.tsx    ← reads manifest
│       │   ├── Colors.stories.tsx
│       │   ├── Spacing.stories.tsx
│       │   └── Pipeline.stories.mdx     ← "how it works"
│       └── Components/
│           ├── Button.stories.tsx
│           ├── Card.stories.tsx
│           └── Badge.stories.tsx
└── README.md                      ← explains full pipeline
```

---

## 10. Open technical questions (for future discussion)

1. **Manifest schema publication**: Should `tokens.manifest.json` schema be published at
   `https://artx.dev/schemas/manifest/v1.json`? Yes — but that's a website task, not this epic.

2. **Multiple manifests vs merged manifest**: Should artx produce one manifest per domain
   (current plan) or a single `build/tokens.manifest.json` merging all domains? Multiple files
   keeps domains independent; a merge script or CLI flag can combine later.

3. **Cap-height / x-height constants**: The metrics overlay needs font-specific constants
   (Inter: cap 0.73, x-height 0.53). These should be stored in the token config, not hardcoded
   in the story component. Out of scope for now — use Inter constants.

4. **WCAG contrast pre-computation**: Should contrast ratios be computed in the Rust
   `renderer-manifest` crate, or in the React story at render time? Pre-computing in Rust is
   more correct (single source of truth). Add to manifest schema as `"contrastOnWhite": 4.52`.
   Decision: **compute in Rust manifest renderer** for colors domain.

5. **Runtime theme switch**: The user mentioned planning a runtime theme switch. The manifest
   schema supports this — multiple manifests (one per theme) can be loaded and swapped. No
   structural changes needed; keep as future work.

6. **Figma inbound adapter (future epic)**: When a Figma adapter is built, it will implement
   `TokenSource` and produce a `TokenRegistry`. The `renderer-manifest` will produce the same
   manifest format from that registry. No changes to the manifest schema, no changes to
   Storybook stories. The inbound adapter choice is fully decoupled from the manifest and all
   downstream consumers. The open question — Figma-specific adapter vs generic DTCG transformer
   for Figma output — is deferred to that epic.

---

## 11. Delivery phases

### Phase 1 — artx: `renderer-manifest` crate
**Owner:** artx-cli Rust workspace
**Deliverables:**
- `crates/renderer/manifest/` with schema structs + `ManifestRenderer`
- Wired into `handlers.rs` for `format: "manifest"`
- `artx.config.yaml` `output.paths.manifest` supported
- Tests: golden file test for each domain (typography, colors, spacing)
- Docs: `lib.rs` doccomments + `docs/renderer-manifest.md`

### Phase 2 — Storybook: dependency upgrade + Stylite removal
**Deliverables:**
- `package.json` at latest stable versions, pnpm
- SB8 config updated
- `.stylite/` deleted
- Old Colliers brand assets removed
- Storybook starts with zero errors

### Phase 3 — Token files + artx wiring
**Deliverables:**
- `tokens/*.json` (DTCG format) for all three domains
- `artx.config.yaml` for the example
- `artx build` produces CSS + manifest in `build/`
- CSS vars imported in Storybook preview
- Storybook stories import from manifest JSON

### Phase 4 — Sophisticated foundation stories
**Deliverables:**
- Typography: TypeSpecimen with metrics overlay + viewport selector + scale ladder
- Colors: ColorPalette with WCAG badges + copyable values
- Spacing: SpacingScale with proportional bars + responsive comparison
- Pipeline: "How it works" MDX story

### Phase 5 — Neutral component stories
**Deliverables:**
- Button, Card, Badge components using artx CSS tokens
- Simple, brand-neutral demos

### Phase 6 — Documentation + CI
**Deliverables:**
- `examples/storybook/README.md` — full pipeline walkthrough
- CI step: `artx build` before storybook build
- `docs/storybook-integration.md` in the monorepo

---

## 12. Acceptance criteria

### Track A
- [ ] `artx build --format manifest` produces valid `tokens.manifest.json`
- [ ] Schema is versioned and documented
- [ ] Typography manifest includes scale, group, step, viewport values, CSS vars
- [ ] Colors manifest includes WCAG contrast ratios (black + white)
- [ ] Spacing manifest includes px + rem per viewport
- [ ] All existing renderer tests still pass
- [ ] Manifest format is stable across artx patch versions

### Track B
- [ ] `pnpm storybook` starts with no errors on Node 24
- [ ] `artx build` runs before storybook and populates `build/`
- [ ] No Stylite references in any file
- [ ] No Colliers brand references in any file
- [ ] Typography story shows metrics overlay, viewport selector, scale ladder
- [ ] Colors story shows WCAG badges and copyable CSS vars
- [ ] Spacing story shows proportional scale bars and responsive comparison
- [ ] Pipeline story explains the artx flow end-to-end
- [ ] All token values in stories come from the artx manifest (no hardcoded values)
- [ ] README explains: clone → `artx build` → `pnpm storybook`

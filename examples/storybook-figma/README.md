# storybook-figma — live Figma source example

This example sources its **entire design-system foundation from the live
Figma API** — every domain in `gecco.config.yaml` is `type: figma`:

| Domain        | Figma collection   | Shape                                                           |
| ------------- | ------------------ | --------------------------------------------------------------- |
| `colors`      | `Color Primitives` | Static primitive palette (collection default mode)              |
| `typography`  | `Typography`       | Responsive — one value per Figma mode (viewport fan-out)        |
| `spacing`     | `Spacing`          | Responsive — one value per Figma mode (viewport fan-out)        |
| `viewports`   | `Viewports`        | Static dimension values (single mode) — the viewport contract |

Each domain is fetched, normalized, and **materialized to on-disk DTCG schema
files** under `src/tokens/<domain>/` (the committed artifacts you see in this
repo), then re-ingested through the same 2025.10 resolver path a hand-authored
`file` source uses — so these domains are pipeline-level drop-in replacements
for file domains. The responsive domains' `@media` thresholds come from the
`viewports` domain's in-build registry. Widths define order and names are shared
directly with responsive modes. The contract is loaded before domain builds, so it
does not depend on a materialized file or YAML domain order.

The colors CSS and manifest contain only variables belonging to `Color
Primitives`. Storybook renders that manifest directly; semantic and component
colors are excluded at ingestion, not hidden by a palette-specific UI filter.
After changing the collection, run `pnpm gecco:build:colors` to refresh both the
materialized tokens and the generated palette output.

## Prerequisites

Before the next live build, rename the former Figma `Breakpoints` collection to
`Viewports` and its `breakpoint/*` variable group to `viewport/*`. The checked-in
DTCG snapshot has migrated; this repository change cannot rename the live Figma
collection. Keep the existing widths and matching typography/spacing mode names.

You need a Figma **Personal Access Token (PAT)** with access to the source
file referenced in `gecco.config.yaml` (`file_key`). There is no offline or
fixture path — `figma` domains always perform a live fetch.

Two ways to make the token available:

- **Local dev (recommended):** copy the repo-root `.env.example` to `.env`
  and set `FIGMA_PAT` there. `gecco` auto-loads `.env` at startup (searched
  in the current directory and its ancestors) — no `export` needed. `.env`
  is gitignored; never commit it.
- **Or export it directly** (also works, and always takes precedence over
  `.env` if both are set):

  ```bash
  export FIGMA_PAT="figd_..."
  ```

The PAT is never written to config or logs — only the environment variable
name (`pat_env: "FIGMA_PAT"`) is stored in `gecco.config.yaml`.

## Usage

```bash
pnpm install

# Build all domains — fetches from Figma, materializes src/tokens/**,
# regenerates build/ (CSS + manifest per domain)
pnpm gecco:build

# Build a single domain
pnpm gecco:build:typography

# Validate configuration + connectivity without writing output
../../packages/gecco-engine/target/release/gecco validate

# Run Storybook against the generated build/ output
pnpm storybook
```

A fresh build re-fetches and re-materializes the committed `src/tokens/**`
artifacts, so commit them after a design-system change in Figma. The
generated `build/` directory is gitignored — it is always reproducible from
the committed tokens + a PAT.

## Troubleshooting

- A configured Figma collection is not available: `build` and `validate` fail
  with the missing and available names. Update `collection`/`collections` to
  match the API name exactly, then rebuild. The failing domain does not replace
  existing artifacts or emit empty CSS/manifest placeholders.
- Storybook cannot resolve `@build/colors/css/colors.css` or a generated manifest:
  complete `pnpm gecco:build` successfully before running `pnpm storybook`. The
  build script runs `clean` first, so a failed build may leave outputs absent.
- `validate`/`build` fails with a PAT-related error: confirm `FIGMA_PAT` is
  set (via `.env` or exported in the current shell) and the token has
  access to the file.
- `Failed to resolve token references`: a `collections` allow-list is
  excluding a collection whose variables are aliased _and_ the adapter
  version predates alias-inlining support — update
  `adapter-tokens-figma` or widen the allow-list.
- `Failed to load domains.viewports`: the contract source is unavailable.
  Correct the collection name and credentials; there are no fallback definitions.
- `unknown viewport`: a normalized Figma mode does not match a `viewport.*`
  token. Rename the source mode or add the missing viewport to the contract.
- Network/proxy environments: set `source.figma.base_url` in
  `gecco.config.yaml` to point at an internal Figma API proxy.

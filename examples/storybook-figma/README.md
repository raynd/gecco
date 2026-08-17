# storybook-figma — Figma inbound adapter parity example

This example is the Figma-sourced counterpart to
[`examples/storybook-dtcg`](../storybook-dtcg). Its purpose is to prove that
the `artx-adapter-tokens-figma` inbound adapter is a **drop-in replacement**
for the file-based inbound adapter at the pipeline level:

- Only the `colors` domain's `source` differs (`type: figma` instead of
  `type: file`) — see `artx.config.yaml`.
- `typography` and `spacing` are unchanged file-based domains, identical to
  `storybook-dtcg`.
- Output formats, manifest schema/shape, naming templates, WCAG contrast
  computation, and the Storybook story/UI components are all unchanged.

## Prerequisites

You need a Figma **Personal Access Token (PAT)** with access to the source
file referenced in `artx.config.yaml` (`file_key`). Export it as an
environment variable matching the configured `pat_env` before running any
`artx` command against this example:

```bash
export FIGMA_PAT="figd_..."
```

The PAT is never written to config or logs — only the environment variable
name (`pat_env: "FIGMA_PAT"`) is stored in `artx.config.yaml`.

## Colors domain configuration

```yaml
colors:
  source:
    type: figma
    figma:
      file_key: "mKha9WPkMOTMdTieDrhLIL"
      pat_env: "FIGMA_PAT"
      collections: ["Color Semantic"] # only the semantic light/dark tokens
      mode_map: { "Light": "light", "Dark": "dark" }
      mode: light # canonical mode selected for this build
```

- `collections` restricts which Figma variable collections are emitted as
  top-level tokens. Variables in other collections (e.g. a `Color
  Primitives` collection) that are only referenced *via alias* by an
  allow-listed variable are still resolved correctly — their literal value
  is transparently inlined rather than left as a dangling reference.
- `mode_map` normalizes the file's raw Figma mode names ("Light"/"Dark") to
  the canonical mode identifiers used across the pipeline.
- `mode` selects which canonical mode's values populate this domain's
  build. Switch to `mode: dark` and rebuild to see the palette flip (e.g.
  `color.background` goes from `#ffffff` to `#0a0a0a`).

## Usage

```bash
pnpm install
export FIGMA_PAT="figd_..."

# Build all domains (typography + spacing from files, colors from Figma)
pnpm artx:build

# Build only the Figma-sourced colors domain
pnpm artx:build:colors

# Validate configuration + connectivity without writing output
../../packages/artx-cli/target/release/artx validate

# Run Storybook against the generated build/ output
pnpm storybook
```

## Troubleshooting

- `validate`/`build` fails with a PAT-related error: confirm `FIGMA_PAT` is
  exported in the current shell and the token has access to the file.
- `Failed to resolve token references`: a `collections` allow-list is
  excluding a collection whose variables are aliased *and* the adapter
  version predates alias-inlining support — update
  `artx-adapter-tokens-figma` or widen the allow-list.
- Network/proxy environments: set `source.figma.base_url` in
  `artx.config.yaml` to point at an internal Figma API proxy.

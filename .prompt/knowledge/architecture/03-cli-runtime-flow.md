# 03 — CLI Runtime Flow

## Runtime path (`artx build`)

1. CLI parses command/config (`crates/cli`)
2. Inbound sources provide token data (`ports/source`)
3. Core domain resolves + evaluates + processes tokens (`crates/core`)
4. Outbound renderers generate target outputs (`crates/renderer/*`)
5. Sink writes outputs to filesystem (`ports/sink` implementation)

## Data flow

`parse → resolve → evaluate → process domain → render → persist`

## Supported output formats (current)

- css
- scss
- js
- json
- manifest
- storybook

## Contract posture

Manifest output is the stable consumer contract.
Storybook generation is implemented as a renderer, not a one-off script.


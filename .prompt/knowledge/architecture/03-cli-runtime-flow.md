# 03 — CLI Runtime Flow

The CLI (`artx-cli`) is the composition root. It selects an inbound adapter to
build a domain value, runs the source-agnostic domain pipeline, then selects
outbound adapters to render and persist. Two pipelines share this shape.

## Token pipeline (`artx build`, current)

1. CLI parses command/config (`artx-cli`).
2. An **inbound token adapter** provides token data via `TokenSource`
   (`artx-adapter-tokens-file` for JSON/YAML/resolver, `artx-adapter-tokens-preset`
   for scales).
3. **`artx-domain-tokens`** resolves aliases, evaluates expressions, and processes
   domain handlers.
4. **Outbound render adapters** generate target outputs (`render-css`, `-scss`,
   `-js`, `-json`, `-manifest`, `-storybook`).
5. **`artx-adapter-sink-fs`** writes outputs to the filesystem.

Data flow: `parse → resolve → evaluate → process → render → persist`

## Component pipeline (planned)

1. CLI parses a component command/config.
2. **`artx-adapter-components-json`** reads a spec via `ComponentSpecSource`.
3. **`artx-domain-components`** builds/validates the component AST
   (props, states, slots, variants).
4. **Outbound code adapters** emit framework code (`render-react` → TSX,
   `render-hbs` → Handlebars + Zag.js binder).
5. **`artx-adapter-sink-fs`** writes the generated code.

Data flow: `read spec → build AST → validate → emit code → persist`

## Supported token output formats (current)

- css, scss, js, json, manifest, storybook

## Contract posture

- Manifest output is the stable consumer contract.
- Storybook generation is an implemented renderer, not a one-off script.
- Both pipelines route all I/O through adapters behind ports; the domains stay pure.

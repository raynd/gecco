# Component design tokens

The [source fixture](../../rust/engines/design-token-engine/examples/component-tokens/button.tokens.json)
contains design values for Button and Input. The [Button specification](../../rust/engines/ui-component-generator/examples/button/button.json)
owns the structure, behavior and bindings. Input has values only: there is no Input
specification or generated Input. Neither component requires a new token type.

## Run the offline example

From the repository root:

```sh
cd rust/engines/design-token-engine/examples/component-tokens
cargo run -p gecco-cli -- build components --format catalog
cargo run -p gecco-cli -- component ../../../ui-component-generator/examples/button/button.json \
  --token-catalog build/catalog/components.token-catalog.json --target react --output build/ui
```

The first command reads the adjacent `gecco.config.yaml` and compiles the JSON
through the existing file loader, token resolver and catalog renderer. The second
reads the resulting catalog (not the DTCG source) and emits `build/ui/button.tsx`
and `build/ui/button.css`. These are experimental component artifacts. No Figma
connection or sandbox build is needed.

## Authoring and binding

- Give each leaf an explicit `$type` and `$value`. For this JSON file adapter,
  use color strings, dimensions such as `"0.5rem"` and numbers for unitless
  line heights. A radius or padding is a `dimension`, not a special token type.
- A whole-value alias like `"{controls.accent}"` resolves in the token engine:
  both `colors.button.primary.bg` and `colors.input.focus-border` become
  `#0069d9`. The catalog does not preserve the alias expression. The example
  also shares padding, corners and border widths using dimension aliases.
- A spec binding like `{ "$token": "dimensions.button.border-width" }` names
  a catalog entry. It does not interpret DTCG. The Button's size dispatch
  (`spacing.button-{value}.padding-y`) expands to one entry per size.
  `md` is a component size, **not** a viewport. Keep static non-color paths
  to at most three segments: the current build interprets the penultimate
  segment of a longer non-color path as a viewport.

## What catalog v1 can represent

`gecco/token-catalog/1` carries a domain, ordered `viewports`, and entries
indexed by original token path. Each entry has a `tokenType` and CSS-oriented
**string** values keyed by `static` or a declared viewport. For example:

```json
{ "tokenType": "dimension", "values": { "static": "0.375rem" } }
```

This example is entirely static. For scoped entries, component resolution uses
the requested viewport (default: first), then earlier viewports, then `static`.
The consumer can also merge a directory of `*.token-catalog.json` files;
conflicting values or types for the same path are errors.

| Authoring type | Catalog projection and limits |
| --- | --- |
| `color`, `dimension`, `number` | CSS strings such as `#0069d9`, `1px`, `1.50`. The JSON file parser used here accepts string colors, not structured color-space objects. |
| `fontFamily`, `fontWeight` | `font-family` and `font-weight` entries; lists join with `, ` and weights become strings. Use literal family/weight values: aliases parsed as font names or named weights are not resolved as whole-token references by this file path. |
| `duration`, `cubicBezier`, `transition` | Duration with unit, `cubic-bezier(...)`, or duration plus optional delay and timing function. The transition projection does not encode a CSS property list. |
| `typography`, `border`, `shadow`, `gradient`, `strokeStyle` | **Not usable as compound CSS bindings.** Typed values currently project to placeholders (`typography-token`, `border`, `shadow`, `gradient`, `stroke-style`), not expanded CSS. Bind the available scalar properties separately. |

This catalog is not a lossless DTCG export or a stylesheet. Successful schema
validation alone does not establish that a CSS property received a usable
value. The offline `commands_integration` tests build the real catalog and
check the declarations in the generated Button stylesheet.

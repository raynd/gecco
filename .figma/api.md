# fetch local variables

```bash
curl -s -H "X-Figma-Token: figd_khPdc4tOjhCQnv4Y_vJ3nqxfk8GBaxXNPSEfUHhK" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq .
```

## fetch public variables

```bash
curl -s -H "X-Figma-Token: figd_khPdc4tOjhCQnv4Y_vJ3nqxfk8GBaxXNPSEfUHhK" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/published" \
  | jq .

```

## Useful jq filters for your CLI adapter

### List all collection names

```bash
curl -s -H "X-Figma-Token: $FIGMA_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variableCollections[] | .name]'
```

### Get all COLOR variables with values

```bash
curl -s -H "X-Figma-Token: $FIGMA_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables[] | select(.resolvedType == "COLOR") | {name, valuesByMode}]'
```

### Get all FLOAT variables (spacing, typography, radius)

```bash
curl -s -H "X-Figma-Token: $FIGMA_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables[] | select(.resolvedType == "FLOAT") | {name, scopes, valuesByMode}]'
```

### Get all local variable collections and their variables

```bash
curl -s -H "X-Figma-Token: YOUR_ACCESS_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local"
```

### Get published variables from this file as a library

```bash
curl -s -H "X-Figma-Token: YOUR_ACCESS_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/published"
```

### Get all published styles

```bash
curl -s -H "X-Figma-Token: YOUR_ACCESS_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/styles"
```

### Get all published styles

```bash
curl -s -H "X-Figma-Token: YOUR_ACCESS_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/styles"
```

### Full file with component metadata

```bash
curl -s -H "X-Figma-Token: YOUR_ACCESS_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL"
```

### Extract just the variable collections

```bash
curl -s -H "X-Figma-Token: YOUR_ACCESS_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '.meta.variableCollections'
```

### Extract just spacing variables

```bash
curl -s -H "X-Figma-Token: YOUR_ACCESS_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables | to_entries[] | select(.value.name | startswith("space/")) | .value]'
```

### Extract color primitives

```bash
curl -s -H "X-Figma-Token: YOUR_ACCESS_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables | to_entries[] | select(.value.name | startswith("primary/") or startswith("neutral/")) | {name: .value.name, values: .value.valuesByMode}]'
```

### Get typography variables only

```bash
curl -s -H "X-Figma-Token: YOUR_ACCESS_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '[.meta.variables | to_entries[] | select(.value.name | startswith("type/")) | {name: .value.name, type: .value.resolvedType, values: .value.valuesByMode}]'
```

### Extract variable collections

```bash
curl -s -H "X-Figma-Token: YOUR_ACCESS_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '.meta.variableCollections'
```

### Extract variable collections

````bash
curl -s -H "X-Figma-Token: YOUR_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '.meta.variableCollections'

### Extract breakpoint variables

```json
[
  { "name": "breakpoint/VPXS", "value": 0 },
  { "name": "breakpoint/VPS",  "value": 576 },
  { "name": "breakpoint/VPM",  "value": 768 },
  { "name": "breakpoint/VPL",  "value": 1024 },
  { "name": "breakpoint/VPXL", "value": 1440 }
]
````

### Get Typography collection with mode IDs + all type values per breakpoint

```bash
curl -s -H "X-Figma-Token: YOUR_ACCESS_TOKEN" \
  "https://api.figma.com/v1/files/mKha9WPkMOTMdTieDrhLIL/variables/local" \
  | jq '{
    modes: [.meta.variableCollections | to_entries[] | select(.value.name == "Typography") | .value.modes[] | {name: .name, modeId: .modeId}],
    variables: [.meta.variables | to_entries[] | select(.value.name | startswith("type/")) | select(.value.name | endswith("/font-size")) | {name: .value.name, valuesByMode: .value.valuesByMode}]
  }'
```

### Parse into usable tokens

```js
const FILE_KEY = "mKha9WPkMOTMdTieDrhLIL";
const TOKEN = "YOUR_ACCESS_TOKEN";

const res = await fetch(
  `https://api.figma.com/v1/files/${FILE_KEY}/variables/local`,
  { headers: { "X-Figma-Token": TOKEN } },
);
const data = await res.json();

// Parse into usable tokens
const variables = Object.values(data.meta.variables);
const collections = Object.values(data.meta.variableCollections);

// Get spacing tokens as a flat map
const spacingTokens = variables
  .filter((v) => v.name.startsWith("space/"))
  .reduce((acc, v) => {
    const modeId = Object.keys(v.valuesByMode)[0];
    acc[v.name.replace("space/", "")] = v.valuesByMode[modeId];
    return acc;
  }, {});

console.log(spacingTokens);
// { hairline: 1, nano: 2, micro: 4, tiny: 6, small: 8, ... }
```

## All tokens (single fetch)

GET /v1/files/:key/variables/local

# All components (buttons, cards, icons)

GET /v1/files/:key/components

# Export icons as SVG

GET /v1/images/:key?ids=34:21,34:24,...&format=svg

## Notes

Key mapping notes for your DTCG adapter

| Figma field                                | DTCG equivalent           |
| ------------------------------------------ | ------------------------- |
| resolvedType: "COLOR"                      | $type: "color"            |
| resolvedType: "FLOAT" + scope FONT_SIZE    | $type: "fontSize"         |
| resolvedType: "FLOAT" + scope GAP          | $type: "spacing"          |
| resolvedType: "STRING" + scope FONT_FAMILY | $type: "fontFamily"       |
| variable.name with / separators            | DTCG group nesting        |
| Alias values (type: "VARIABLE_ALIAS")      | DTCG $value: "{ref.path}" |
| Modes (Light/Dark)                         | DTCG $extensions.mode     |

The scopes array on each variable is especially useful for your adapter — it tells you the semantic intent of a FLOAT variable (is it a font size, spacing, corner radius, etc.) without relying on naming conventions alone.

## Authentication

### File Key

mKha9WPkMOTMdTieDrhLIL

### PAT

figd_khPdc4tOjhCQnv4Y_vJ3nqxfk8GBaxXNPSEfUHhK

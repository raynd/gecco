## Fetch all at once

figd_sCHRicXJp1CAR0jGgACPlnsLf7fWberlYJ-KMvzR

```bash
export FIGMA_PAT=YOUR FIGMA PAT
export FILE_KEY=YOUR FIGMA FILE KEY

curl -s \
 -H "X-Figma-Token: $FIGMA_PAT" \
 "https://api.figma.com/v1/files/$FILE_KEY/variables/local" \
 > variables.json
```

```bash
# print formatted in shell
# macOS - if jq is not installed
brew install jq


curl -s \
  -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/$FILE_KEY/variables/local" \
  | jq -C | less -R
```

## Figma Collections

```bash
curl -s -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/$FILE_KEY/variables/local" \
  | jq '[.meta.variableCollections[] | .name]'

[
  "Card Sizing",
  "Color Primitives",
  "Typography",
  "Button",
  "Color Semantic",
  "Button Appearance",
  "Button Shape",
  "Radius",
  "Grid",
  "Button State",
  "Button Sizing",
  "Card Shape",
  "Card Appearance",
  "Breakpoints",
  "Card Section Sizing",
  "Card Size",
  "Card State",
  "Component Tokens",
  "Card Section Size",
  "Media Size",
  "Spacing",
  "Media Shape",
  "Button Shape Sizing",
  "Card Section Border"
]
```

## Color Primitives

```bash
curl -s \
  -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/$FILE_KEY/variables/local" \
| jq '
  .meta as $meta
  | (
      $meta.variableCollections
      | to_entries[]
      | select(.value.name == "Color Primitives")
      | .key
    ) as $collectionId
  | {
      collection: $meta.variableCollections[$collectionId],
      variables: [
        $meta.variables[]
        | select(.variableCollectionId == $collectionId)
      ]
    }
' | jq -C | less -R


curl -s \
  -H "X-Figma-Token: $FIGMA_PAT" \
  "https://api.figma.com/v1/files/$FILE_KEY/variables/local" \
| jq '
  .meta as $meta
  | (
      $meta.variableCollections
      | to_entries[]
      | select(.value.name == "Color Primitives")
      | .key
    ) as $collectionId
  | {
      collection: $meta.variableCollections[$collectionId],
      variables: [
        $meta.variables[]
        | select(.variableCollectionId == $collectionId)
      ]
    }
' > colors.json

```

# Roadmap

## Now

- Harden typography generation ergonomics (fail on invalid scale names; enforce
  min 8-step harmonized scale; dynamic Storybook scale metadata).
- Shared bare overlay primitives + composed UI (dialog bar, modal, cookie
  disclaimer, confirm dialog) with Storybook coverage.

## Next (short-term, explicitly defined)

- Add `artx-adapter-tokens-figma` (Figma API inbound source) — adapter seam is now stable.
- Add `artx-adapter-sink-fs` parity + integration tests.
- Schema updates: component spec JSON schema + component output config surface.
- Docs app updates: architecture crate map, component command reference.

## Later (long-term, intentionally sparse)

- Additional framework code targets (e.g. Web Components, Vue, Svelte) as further
  `artx-adapter-render-*` crates behind `ComponentRenderer`.
- Publish/report outbound adapters (`TokenPublish`/`TokenReport`).
- Harness platform end goal (design-system-in-a-box) — captured only as concrete,
  validated goals land.

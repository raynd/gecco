# Roadmap

## Now

- **Hexagonal restructure (Phases 0–5).** Refactor `artx-cli` into strict
  ports-and-adapters crates (`artx-<layer>-<role>-<subject>`), splitting `core`
  into `artx-domain-tokens` + port crates and turning parser/generator/renderers
  into adapters. Outbound output stays byte-stable (parity-guarded).
- Keep docs/config/runtime contracts aligned and current.
- Keep the Storybook example + typography-scale presets stable as reference
  consumers (per-set token folders, DTCG resolver responsive sets).

## Next (short-term, explicitly defined)

- Harden typography generation ergonomics (fail on invalid scale names; enforce
  min 8-step harmonized scale; dynamic Storybook scale metadata).
- Add `artx-adapter-tokens-figma` (Figma API inbound source) once the adapter
  seam is stable.
- Shared bare overlay primitives + composed UI (dialog bar, modal, cookie
  disclaimer, confirm dialog) with Storybook coverage.

## Later (long-term, intentionally sparse)

- Additional framework code targets (e.g. Web Components, Vue, Svelte) as further
  `artx-adapter-render-*` crates behind `ComponentRenderer`.
- Publish/report outbound adapters (`TokenPublish`/`TokenReport`).
- Harness platform end goal (design-system-in-a-box) — captured only as concrete,
  validated goals land.

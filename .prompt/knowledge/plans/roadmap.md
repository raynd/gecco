# Roadmap

## Now

- Keep docs/config/runtime contracts aligned and current.
- Keep Storybook example stable as the reference UI consumer.
- Maintain the specimen QA controls (spec toggle, grid overlay, text-box trim).

## Next (short-term, explicitly defined)

- Harden typography generation ergonomics and correctness:
  - fail on invalid scale preset names
  - enforce minimum 8-step harmonized type scale
  - ensure Storybook typography scale labels/metadata are dynamic
- Implement shared bare overlay primitives for composition-first UI architecture.
- Build short-term components on top of the shared primitive layer:
  - dialog bar
  - modal
  - cookie disclaimer
  - confirm dialog
- Add focused Storybook coverage for behavior, accessibility defaults, and composition boundaries.
- Add typography scale preset selection to CLI onboarding flow (`init` selection and/or `--scale` flag), and evaluate a safe re-init/update path.

## Later (long-term, intentionally not defined today)

- Long-term component and integration themes are intentionally left open for a dedicated roadmap pass.
- Capture only concrete, validated long-term goals in this section (avoid speculative placeholders).

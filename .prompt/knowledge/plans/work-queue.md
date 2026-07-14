# Work Queue

## Today — 2026-07-14

### doing
- Implement DTCG strict-alignment rollout incrementally across schema + parser + config/runtime.

### todo
#### DTCG alignment — decision baseline (accepted)
- **Canonical input format**: strict DTCG-compliant tokens as the primary/required authoring path.
- **Dimension normalization**: `dimension` values must be scalar strings (e.g., `1rem`, `16px`) in schema + parser acceptance rules.
- **Type inheritance safety**: avoid broad root `$type` on mixed-domain files; enforce group-level token type correctness with explicit validation errors.
- **Responsive strategy**: move from token-level responsive `$extensions` to **multi-file mode/override inputs**.
- **Backward compatibility policy**: support legacy `$extensions.artx.responsive` only via compatibility layer (warn + optional flag), not as default.
- **Outbound contract**: keep generated outputs unchanged (CSS/manifest/etc.) while changing input ingestion and normalization.

#### Refactor surface map (explicit scope)
- **Schemas**:
  - `schemas/typography.schema.json`
  - `schemas/config.schema.json`
  - related docs schema snippets and examples
- **Inbound adapters**:
  - parser DTCG adapter normalization + validation behavior
  - compatibility transform for legacy extension-based responsive inputs
- **Core domain + ports**:
  - token ingestion pipeline
  - mode/override merge model
  - source/render ports where responsive context is carried
- **Generators**:
  - typography generator input/output compatibility with strict dimension typing
  - generated token shape alignment to DTCG composite/property rules
- **CLI/config layer**:
  - config model for override files/modes
  - validate/build command behavior and strict/legacy mode switching
- **Examples and fixtures**:
  - `examples/storybook` inputs and build flow
  - token example files and test fixtures migrated to file-based responsive overrides
- **Docs + migration guidance**:
  - authoring guidance updates
  - migration playbook and deprecation timeline

#### Phase 1 — schema and validation hardening
- Update `schemas/typography.schema.json` and related schema docs:
  - enforce DTCG-safe `dimension` shape (string-based)
  - tighten typography composite sub-property typing and alias acceptance
  - add explicit constraints for mixed token groups and `$type` inheritance pitfalls
- Update `schemas/config.schema.json` for responsive input files/modes:
  - add file-based responsive override configuration surface
  - mark `$extensions` responsive path as legacy compatibility mode
- Add validator rules and actionable CLI errors for:
  - invalid dimension objects where scalar dimension strings are required
  - invalid type inheritance / mixed-group misuse
  - unresolved or type-incompatible aliases inside typography composites

#### Phase 2 — parser/core input model changes
- Introduce a **Mode Merge Pipeline** in core:
  - base token file + ordered override files (e.g., desktop, xl)
  - deterministic merge semantics and conflict reporting
- Keep existing renderer interfaces stable by emitting a unified internal `TokenRegistry`.
- Implement compatibility adapter:
  - parse legacy `$extensions.artx.responsive`
  - transform into internal mode overrides
  - emit deprecation warning and migration hint

#### Phase 3 — CLI/config UX and migration support
- Add config examples for mode/file-based responsive typography and colors.
- Add migration command/doc path:
  - convert extension-based responsive tokens to file-based overrides
  - dry-run diff output for confidence
- Add explicit runtime switch:
  - strict DTCG mode (default)
  - legacy compatibility mode (opt-in, temporary)

#### Phase 4 — verification and rollout
- Add targeted tests:
  - schema validation fixtures for valid/invalid DTCG cases
  - mode merge precedence and alias resolution tests
  - parity tests proving outbound CSS/manifest unchanged for equivalent inputs
- Update docs pages:
  - DTCG compliance statement
  - responsive authoring guide (file modes/overrides)
  - deprecation timeline for extension-based responsive input

### blocked
- None.

### done
- DTCG compliance review (double-check pass, 2026-07-14):
  - `schemas/breakpoints.schema.json` migrated `dimension` `$value` from object `{value,unit}` to scalar string pattern (was still object-form — a missed Part-A violation).
  - Removed orphaned `viewportNumberMap` definition from typography schema.
  - Parsers now HARD-FAIL on object-form dimension/number `$value` (previously dropped silently, letting non-compliant input pass validate/build with data loss); DTCG alias strings (`{...}`) still pass through for the resolver. Added `is_reference` guard + focused unit tests in both parsers.
  - Example token migration completed: `examples/minimal` (restored — committed output-parity fixture) and `packages/artx-website` token files migrated to scalar dimensions; orphaned `typography.yaml` authoring examples rewritten without root `$type` and without responsive extensions (file/mode override model documented inline).
  - Verified: `cargo test --workspace` green (incl. output_parity); `artx validate`+`build` pass for minimal/website/storybook; object-form dimension now fails loudly with a DTCG-referencing error.
  - Known remaining gap: composite typography sub-property alias resolution (`{font.family.sans}` inside a `typography` `$value`) — schema allows it, string-based aliases (colors/spacing) resolve, but composite resolution is a not-yet-rendered path tracked as follow-up.
- DTCG schema hardening (phase-1 baseline):
  - `schemas/typography.schema.json` now models `dimension` as scalar strings (no `{value,unit}` objects).
  - removed root `$type` requirement pattern from typography schema example to avoid mixed-type inheritance confusion.
  - removed responsive token extension fields from canonical typography token-extension shape.
- Config model/schema prepared for file-based responsive overrides:
  - added `domains.<name>.source.overrides` to `schemas/config.schema.json`.
  - wired `source.overrides` into CLI config model (`RawSource`/`SourceConfig`) with path resolution.
- Build/validate input pipeline now supports ordered override-file merges:
  - base source + ordered overrides merged by token path (later files override earlier entries).
  - override files validated for existence and parse correctness.
- Parser strict dimension behavior updated:
  - JSON/YAML dimension parsing now accepts scalar dimension strings only.
  - parser fixtures migrated to scalar dimension form.
  - added parser tests asserting dimension-object inputs are not accepted.
- Generated typography source serialization updated to emit dimension scalars in YAML (`1rem`) instead of object form.
- Storybook breakpoint token input migrated to scalar dimension strings.
- Moved plan files under `/.prompt/knowledge/plans/`.
- Introduced `onboarding.md` and `context.md` at `.prompt` root.
- Added `implementation-tracker.md`.
- Fixed docs app theme token overrides causing inconsistent light mode.
- Added platform docs chapter scaffold:
  - `platform/vision`
  - `platform/artx-cli`
  - `platform/artx-config`
  - `platform/packages`
- Added dynamic viewport handling in Storybook foundation components (no hardcoded `vps/vpm/...` keys).
- Updated CLI viewport ordering to use configured viewports/breakpoints first, then discovered tokens.
- Relaxed typography schema viewport extension keys to allow consumer-defined names.
- Synced `schemas/config.schema.json` with current CLI config surface (`version`, `generate`, `output.paths`, `manifest/storybook` formats).
- Updated docs config reference for schema parity and viewport-agnostic naming guidance.
- Implemented runtime `settings.viewport_aliases` + `settings.viewport_order` wiring in CLI config model and build context.
- Wired viewport alias mapping across CSS/SCSS/JS/JSON/Manifest outputs (outbound labels configurable from config).
- Added renderer tests to lock alias mapping behavior.
- Added docs app taxonomy + blueprint pages and regrouped sidebar chapters by stability/evolution model.
- Applied blueprint headers (`Status`, `Last verified`, `Owner`) across all docs pages under `docs/src/content/docs`.
- Added `architecture/viewport-model` and expanded stable-spec explanations for config, manifest, hexagonal runtime, and breakpoints.
- Added `roadmap.md` and `session-log.md` under `.prompt/knowledge/plans/`.
- Shortened evolving current-state docs pages to brief summaries and links.
- Added a detailed `.prompt/knowledge/plans/test-plan.md` covering smoke tests, unit tests, schema/config checks, docs validation, and example coverage.
- Added and refined Storybook typography QA controls:
  - specimen value toggle
  - vertical rhythm grid overlay with selectable px step
  - text-box trim toggle for leading/ascender/descender alignment checks
- Removed remaining Storybook chrome customization and restored default light shell behavior.
- Aligned Storybook package versions to `8.6.18` to remove compatibility warnings.
- Added explicit short-term roadmap intent for dialog/modal/cookie/confirm component work.
- Refactored docs sidebar IA to prioritize top-level product narrative:
  - `About Artx` (Vision, Roadmap, Documentation Taxonomy)
  - `Getting Started` separated as its own onboarding chapter
  - deep architecture moved later in nav order
- Added `docs/src/content/docs/platform/roadmap.mdx`.
- Rewrote docs platform pages for strategic consistency:
  - `platform/vision`
  - `platform/roadmap`
  - `documentation/taxonomy`
- Reset docs landing page to a clean full-screen baseline hero and removed experimental visual treatments.

---

## Queue rules (solo mode)
- Keep this file rolling (no sprint cadence required).
- Prioritize top 1–3 items in `doing`.
- Move completed items to `done` with short outcome text.
- Archive older entries when this file gets long.

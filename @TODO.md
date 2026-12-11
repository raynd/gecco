# Tasks todo

Historical task notes. For the implemented crate layout and the distinction
between inputs and inbound adapters, see [ADR 0011](docs/decisions/0011-port-and-adapter-directions.md).

Read the following instructions carefully and investigate in the implementation - if feasable and pragmatic. If something is not clear, reach out to the user. make proosal when wver necessary.

## Role & Persona

You are a Senior Rust Software Architect and Systems Engineer. You write clean, idiomatic, and highly modular Rust code adhering to strict Domain-Driven Design (DDD) and Hexagonal Architecture (Ports & Adapters) principles. Kiss, separation of concerns and SOLID principles as well - Clean architecture.

## Objective

Refactor the gecco codebase to establish a clean Hexagonal Architecture folder and file structure, implement a consistent naming convention across outbound adapters, and remove unused crates, domains, scripts, and adapters. The ultimate goal is to achieve a stable, lean codebase where all running builds and Storybook examples function without errors.

## Scope & Execution Steps

1. Scope Reduction & Cleanup (Inbound, Outbound, Domains)
   Audit the repository and remove all unused code, crates, and configuration entry points:

Inbound Adapters (/inbound or crate equivalents):

Keep: tokens-figma, tokens-file, tokens-scale.

Remove: components, tokens-preset.

Outbound Adapters (/outbound or crate equivalents):

Remove: render-react, render-hbs.

Active Domains Only:

Retain only logic, schemas, and token evaluations for: typography, colors, spacing, breakpoints, and layout-stage.

Remove any other domain definitions, unused token models, or legacy types outside these 5 active domains.

Repository Cleanup:

Remove unused scripts, workspace crates, and legacy build targets no longer referenced by the target setup.

Clean up Cargo.toml workspace members and dependency manifests accordingly.

gecco-typography-scales is a must have, right? do not touch it

2. Outbound Architecture & Naming Conventions
   Structure the outbound rendering adapters to cleanly separate shared token compilation logic from specific domain rendering rules.

Architectural Recommendation:
Organize outbound adapters into explicit subdirectories under outbound/renderers (or crate equivalents), isolating reusable core engine mechanics (shared) from domain-specific mappings:

example proposal
outbound/
└── renderers/
├── shared/ # Core formatting logic, string buffers, DTCG mapping helpers
│ ├── mod.rs
│ ├── formatting.rs
│ └── token_writer.rs
└── domains/ # Domain-specific outbound renderers
├── mod.rs
├── breakpoints.rs
├── colors.rs
├── layout_stage.rs
├── spacing.rs
└── typography.rs
Naming Rules:

Rust Files & Modules: snake_case (e.g., layout_stage.rs, token_writer.rs).

Structs & Traits: PascalCase matching the domain (e.g., ColorsRenderer, TypographyRenderer).

Consistency: Ensure every outbound renderer implements a unified Port trait (e.g., RenderPort or DomainRenderer) defined in the core domain layer.

3. Integration & Build Verification
   Storybook Validation: Ensure all 3 active Storybook examples function cleanly against the restructured inbound adapters (tokens-figma, tokens-file, tokens-scale) and outbound pipeline.

Build & Test:

Run cargo check and cargo test across the workspace to ensure zero compilation warnings or broken references.

Run workspace linting (cargo clippy / biome / oxlint if configured) to ensure complete alignment with code quality rules.

Acceptance Criteria
Clean Workspace: Unused crates (tokens-preset, components, render-react, render-hbs) and inactive domain logic are fully deleted and pruned from root configuration files.

Directory Alignment: The outbound adapter structure clearly distinguishes shared rendering primitives from per-domain renderers using explicit, consistent module names.

Working Pipeline: All existing integration pipelines, test suites, and 3 Storybook examples compile and execute successfully.

4. verify if in this folder examples/storybook-dtcg/src/tokens/spacing the file examples/storybook-dtcg/src/tokens/spacing/spacing.json can removed as is has no value, right

## RUST NAMING CONVENTIONS FOR THIS TASK AND THE OVERALL RUST Skills you should align with

### FILE & MODULE NAMES

Rule: Strictly snake_case.

Applies to: All .rs filenames, directories, module identifiers.

Examples: layout_stage.rs, token_writer.rs, domains/, shared_renderers/

### STRUCTS, ENUMS & TRAITS

Rule: Strictly PascalCase.

Applies to: Structs, Enums, Enum variants, Traits, Type aliases.

Examples: ColorsRenderer, TokenParser, DomainRenderer, RenderPort

Acronym Handling: Treat acronyms as camel-cased words, not all-caps.

Preferred: DtcgToken, FigmaParser, JsonBuffer

Avoid: DTCGToken, FIGMAParser, JSONBuffer

### FUNCTIONS, METHODS & VARIABLES

Rule: Strictly snake_case.

Applies to: Function names, method names, variable bindings, struct fields.

Examples: render_colors(), parse_figma_tokens(), background_color, token_count

### CONSTANTS & STATICS

Rule: Strictly SCREAMING_SNAKE_CASE.

Applies to: const and static items.

Examples: MAX_BUFFER_SIZE, DEFAULT_THEME_MODE

### CRATE & WORKSPACE MEMBER NAMES

Rule: Strictly kebab-case or snake_case depending on workspace pattern (kebab-case preferred for Cargo crate names).

Examples: tokens-figma, tokens-file, tokens-scale

---

And again, we shrink now the codebase to a MVP -

-3 running storybook examples with different gecco configs

- gecco-engine with domains
  - typogaphy
  - breakpoints (resolvers),
  - colors
  - spacings
  - layout stage

- output formats
  - css
  - css-in-js (js)
  - scss
  - json
  - dtcg (for converting figma inbput to dtcg tokens)
  - and the manifest, right?

- the inbound adapters
  - token-figma
  - token-file
  - token-scale (this are the calculated tokens from typescale.com, the gecco-typgraphy package, right? so the preset is in my point of view redundant. scale is defined per gecco.config

- we keep the gecco-create package also it is currently broken. we fix this in another session

- the storybooks need to rename to reflect the inbound adapters in rust cli - so rename the storybooks
  - stoybook-figma -> storybook-inbound-tokens-figma
  - stoybook-modular-scale -> storybook-inbound-tokens-scale
  - stoybook-dtcg -> storybook-inbound-tokens-file
    or another sophesticated naming

- take a look at all rust tests and decide which are stale and should be removed

---

## Session 2026-09-11 — DTCG schema URL audit (DONE, committed)

### Completed in this session

1. **Broken DTCG format URL fixed** — `https://www.designtokens.org/dtcg/schema.json` is a 404. Replaced with the official published schema `https://www.designtokens.org/schemas/2025.10/format.json` in all 86 DTCG token files (`examples/*/src/tokens`, `nodejs/packages/gecco-typography/scales`) **and** in the root cause: `render-dtcg` adapter (`rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-dtcg/src/lib.rs`) which wrote the dead URL into every generated file. Verified against the DTCG 2025.10 TR (stable, published 28 Oct 2025): format files → `format.json`, resolvers → `resolver.json` (the 13 resolver files were already correct, all with `version: "2025.10"`). TR doc links (`/tr/2025.10/format|resolver/`) also verified live — keep those.
2. **Fake manifest schema URL replaced** — `https://gecco.dev/schemas/manifest/v1.json` does not exist (404). New approach: canonical `schemas/manifest.schema.json` at repo root; `TokenRenderer::auxiliary_files()` (new trait method, default empty) makes the build ship a copy of `manifest.schema.json` next to each manifest; `$schema` is now `./manifest.schema.json` → offline editor validation, works in scaffolded projects and monorepo examples alike.
3. **Updated** all 13 generated manifests in `examples/*/build/`, docs (`manifest-renderer.mdx`), and the modular-scale README.
4. **Verified**: `cargo check --workspace` clean; tests all green — render-dtcg 4/4, render-manifest 3/3, build_integration 8/8, output_parity 9/9; real end-to-end `gecco build` in `examples/storybook-dtcg` succeeds and emits the schema next to each manifest.

### Remaining for next session (by priority)

1. **DTCG 2025.10 value-shape migration (the big one)** — token files still use legacy 3rd-ED scalar values (`"$value": "0.275rem"`, `"#000000"`), but the 2025.10 format schema requires structured values: dimension = `{ "value": n, "unit": "rem" }`, color = `{ "colorSpace": ..., "components": [...] }`. Pointing `$schema` at `format.json` means strict IDE validation (VS Code) will flag every token. Decision needed: migrate all token files + the gecco parser/renderer to 2025.10 value shapes, or intentionally stay legacy-style and use a lenient local schema for token files. (gecco currently ignores `$schema` when parsing — no functional break, only editor squiggles.)
2. **Rebuild the 3 example storybooks** (`pnpm build` per example) so `storybook-static/` bundles pick up the new manifest `$schema` — gitignored generated output still bakes in the old gecco.dev URL until rebuilt.
3. **Figma example manifests** were updated manually; regenerate with a real `gecco build` once the Figma PAT env var is available.
4. **gecco-create templates**: token files have no `$schema` key at all (json + yaml). Decide whether to add the 2025.10 URL for editor support in freshly scaffolded projects (see item 1 first — adding it before the value-shape migration would create validation noise in new projects).
5. **Optional**: if `gecco.dev` is a domain we control, host `schemas/manifest.schema.json` there for consumers wanting an absolute URL. Local relative refs are the default now; nothing depends on this.
6. **Status check**: the hexagonal refactor task above (items 1–4 of that section) — verify completion; this session did not touch it.
7. Minor: `examples/*/build/` and `storybook-static/` are gitignored — regenerated outputs (incl. new `manifest.schema.json` copies) never enter the repo; no action needed, noted for awareness.

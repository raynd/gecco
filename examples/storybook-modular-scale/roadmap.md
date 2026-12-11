# Gecco UI Roadmap (No-Package Architecture)

> **Status: future feature, not started.** This document describes a planned
> Bare/UI component hierarchy (Phases A–F below). None of it has been
> implemented yet. The Badge/Button/Card components and the
> `components/DesignTokens/` folder that a draft of this plan once
> referenced were removed as unused scaffolding during the Storybook
> examples cleanup; the current `storybook-modular-scale` example only
> contains the `Foundation/Colors`, `Foundation/Spacing`, and
> `Foundation/Typography` stories (see `components/Colors/`,
> `components/Spacing/`, `components/Typography/`). Building the Bare/UI
> component catalog described here remains a deliberate, separate future
> effort — start from Phase A when picked up.

## Goal

No package split.  
Storybook remains a **single flat project** with clear domain folders.

The end state is a token-driven UI system usable for:
- e-commerce websites
- corporate websites
- CMS projects (headful or headless)
- dashboards / internal tools

## Governing skill (source of truth)

This roadmap follows:  
`~/.agents/skills/ui-components/SKILL.md`

Execution rule:
- For all roadmap phases and related implementation tasks, always apply the
  `ui-components` skill constraints as mandatory architecture rules.

Non-negotiable constraints from the skill:
- token-driven architecture
- composition over configuration
- small focused reusable components
- strict separation of structure, styling, and behavior
- SOLID + KISS
- no property/API bloat

## Core architecture decision

1. `nodejs/packages/gecco-storybook-addons` owns shared specimens; example projects own stories and preview configuration
2. Components are organized by domain folders, not by package boundaries
3. All components consume gecco token outputs (CSS + manifest)
4. Storybook is both dev environment and documentation surface

> **Roadmap note (future):** each component is expected to become a package.
> Packaging topology (grouped packages like `foundation`, `ui-base`, `content`,
> or single package per component) will be defined in a later roadmap phase.

## Target structure (flat, domain-first)

### Bare vs UI hierarchy (mandatory)

Every component domain must use two layers:

1. **Bare Components** (`*Base`)
   - minimal semantic markup
   - minimal framework-agnostic styling
   - essential behavior only
   - small stable API
   - no brand/product styling

2. **UI Components**
   - compose Bare components (never duplicate primitives)
   - apply design tokens
   - adapt visuals for concrete use cases

### Shared subcomponents pattern (inspired by storybook-colliers)

Use sharable **SubComponents** as an internal composition layer where it improves reuse:

- colocate by domain/component (for example `components/UI/Button/SubComponents/`)
- keep SubComponents focused and single-purpose
- allow multiple UI wrappers to reuse the same semantic primitive
- avoid creating mega-components with flag-heavy APIs

Rule:
- If a UI component starts duplicating structure/behavior across variants, extract a
  SubComponent before adding more props.

### 1. Foundation domain (future target layout)

`components/DesignTokens/` (planned; current example uses
`components/Colors/`, `components/Spacing/`, `components/Typography/`)
- typography primitives/specimens
- color palettes and contrast info
- spacing scales and responsive spacing views

### 2. UI component domains

`components/UI/`
- Button
- Dropdown
- Modal / Context Modal
- Filter
- Slider
- Card
- additional UI primitives/composites

### 3. Feature/page domains

`components/Features/` (or equivalent)
- PDP-oriented building blocks
- PLP/POP-oriented building blocks
- corporate page sections
- dashboard widgets/panels

## Storybook role

Storybook should:
- host all stories in the same flat project
- demonstrate token-driven implementation end-to-end
- document usage and architecture
- support visual QA and iteration

## Roadmap phases

### Phase A — Folder/domain foundation
- define final flat folder conventions
- define naming conventions for domains and subcomponents
- ensure TypeScript + HTML default types are mandatory in all bare components

### Phase B — Bare component baseline
- define and implement bare components with minimal agnostic behavior
- introduce explicit base primitives (e.g. `ButtonBase`, `InputBase`, `CheckboxBase`)
- enforce separation of concerns (no prop overload / no “property hell”)
- keep HTML + CSS layers clean and separated

### Phase C — Token-driven adaptation layer
- adapt bare components into token-driven UI components
- use local scope custom properties
- use `@layer` and `@scope` consistently
- enforce semantic HTML and accessible defaults in all UI wrappers

### Phase D — Expand component catalog
- add dropdown, context modal, filter, slider, card variants, etc.
- align all with SOLID + KISS principles and accessibility constraints
- prefer explicit specialized components/wrappers over boolean-flag mega components
- extract reusable SubComponents whenever two or more UI components share the same
  structural or behavioral primitive

### Phase E — Feature/page compositions
- compose UI into PDP/PLP/POP and other domain sections
- create reference compositions for e-commerce, corporate, CMS, dashboards

### Phase F — Packaging model (future roadmap feature)
- migrate from flat implementation to package boundaries
- decide package collection strategy, for example:
  - grouped packages (`foundation`, `ui-base`, `content`, etc.)
  - per-component packages (`button`, `card`, `dropdown`, etc.)
- define how packages are configured, collected, and consumed
- keep Storybook as integration/docs shell over packaged components

## Non-goals (for this roadmap item)

- No package extraction
- No monorepo packaging strategy
- No publish/version strategy definition

## Anti-patterns to reject during implementation

- property hell / boolean-flag APIs
- monolithic components
- duplicated CSS
- hard-coded spacing/colors
- coupling HTML structure to visual styling
- mixing business logic into UI primitives

This roadmap defines the next epic in a **flat-first model**, with packaging
explicitly planned as a future feature.

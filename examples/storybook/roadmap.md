# Artx UI Packaging Roadmap

## Goal

Storybook is **not** the package.  
Storybook is the showcase/development environment for **real packages**.

The end state is a package-based design system ecosystem where consumers compose
their own product stack for:
- e-commerce websites
- corporate websites
- CMS projects (headful or headless)
- dashboards / internal tools

## Core architecture decision

1. `examples/storybook` remains an integration shell (demo + docs + visual QA)
2. UI capabilities are delivered as independent packages
3. Packages consume artx token outputs (CSS + manifest)
4. Storybook imports packages to demonstrate real consumer usage

## Target package taxonomy

### 1. Foundation package

`@artx/foundation`
- typography primitives/specimens
- color primitives/palettes
- spacing primitives/scales
- token helpers and contracts

This is the baseline dependency for all higher-level packages.

### 2. Component packages (atomic + composite)

Examples:
- `@artx/button`
- `@artx/dropdown`
- `@artx/modal`
- `@artx/context-menu`
- `@artx/filter`
- `@artx/slider`
- `@artx/card`

Each package:
- owns its API and styling
- depends on foundation tokens/contracts
- ships independently (versionable + releasable)

### 3. Feature/page packages (domain composites)

Examples:
- `@artx/pdp` (product detail page building blocks)
- `@artx/plp` (product listing page building blocks)
- `@artx/pop` (promo/offer page patterns; naming can be finalized later)

These compose lower-level component packages into ready-to-use patterns.

## Storybook role after packaging split

Storybook should:
- import published/local workspace packages
- show integration examples per package
- document token consumption patterns
- run visual regression and UX review

Storybook should **not** be the source of truth for component ownership.

## Roadmap phases (new epic)

### Phase A — Workspace/package foundation
- define package boundaries and naming rules
- create package scaffolding conventions
- define versioning/release strategy per package

### Phase B — Extract foundation
- move typography/colors/spacing display + contracts to `@artx/foundation`
- keep Storybook stories as package consumers

### Phase C — Extract current UI primitives
- extract Button, Badge, Card into standalone packages
- align APIs and token usage contracts

### Phase D — Expand component catalog
- add dropdown, modal, context menu, filter, slider, advanced cards
- ensure accessibility and theming contracts

### Phase E — Domain/page packages
- introduce e-commerce and CMS-oriented composites (PDP/PLP/POP etc.)
- document composition guides for different consumer types

### Phase F — Consumer blueprints
- reference setups for e-commerce, corporate, CMS, dashboard apps
- show minimal install sets (foundation-only vs full stack)

## Non-goals for this roadmap item

- No package extraction implementation yet
- No API freeze yet
- No release pipeline changes yet

This file defines direction for the next packaging epic.

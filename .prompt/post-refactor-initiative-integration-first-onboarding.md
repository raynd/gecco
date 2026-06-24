# Post-Refactor Initiative: Integration-First Onboarding

> **When to execute:** After refactoring plan phases are complete (after Phase 8).
>  
> **Why:** Move `artx-create` from mostly greenfield scaffolding to a robust integration workflow for existing frontend apps.

---

## 1. Objectives

1. Add DTCG-compliant JSON template support in `artx-create`.
2. Support no-template setup for teams that provide their own inbound token source.
3. Support integration mode (in-place setup in existing projects, no new root folder).
4. Make output paths configurable per target in `artx.config.yaml`.
5. Add smart framework-aware path suggestions (Next.js, Nuxt, Storybook, etc.).
6. Keep configuration schema scalable for future growth.

---

## 2. Scope

### 2.1 Template Expansion
- Keep existing YAML templates (`minimal`, `default`).
- Add two JSON templates:
  - `minimal-json` (DTCG-compliant JSON)
  - `default-json` (DTCG-compliant JSON)
- Ensure output parity and schema validity between YAML and JSON variants.

### 2.2 No-Template Mode
- Add `--no-template` option.
- In this mode:
  - generate config + scripts,
  - do not create token files,
  - include clear onboarding note for user-supplied token sources.

### 2.3 Project Modes
- Add explicit setup modes:
  - `standalone` (current behavior: create root folder)
  - `integrate` (in-place setup in an existing project)
- In interactive mode:
  - detect existing project files (`package.json`, framework config),
  - suggest `integrate` mode by default when applicable.

### 2.4 Configurable Output Paths
- Extend `artx.config.yaml` with per-target output destinations.
- Example intent:
  - CSS to `src/styles/tokens.css`
  - JSON to `src/tokens/tokens.json`
- Never overwrite existing files silently; require confirmation/flag.

### 2.5 Auto-Suggestions for Common Stacks
- Heuristic suggestions for output location in:
  - Next.js
  - Nuxt
  - Storybook projects
  - Generic frontend structures
- Suggest only; user always retains final control.

### 2.6 Config Scalability
- Add versioned config schema (e.g. `version: 1`).
- Organize config into stable sections:
  - `input`
  - `output`
  - `targets`
  - `integration`
  - `naming`

---

## 3. Non-Goals (for this initiative)

- No breaking changes to current `artx build` behavior.
- No framework-specific code generation beyond path suggestions.
- No GUI implementation in this phase.

---

## 4. Safety and UX Requirements

1. Do not overwrite user files without explicit confirmation.
2. Provide a dry-run preview of created/modified files in integration mode.
3. Keep generated setup minimal and reversible.
4. Preserve backward compatibility with existing template flow.

---

## 5. Deliverables

1. New JSON template assets and tests.
2. `--no-template` command flow.
3. `--mode standalone|integrate` flow + interactive detection.
4. Extended `artx.config.yaml` schema + parser support.
5. Path suggestion engine (heuristics + fallback defaults).
6. Documentation updates for all new creation modes.

---

## 6. Exit Criteria

- Users can initialize Artx in existing apps without creating a new root folder.
- Users can choose YAML template, JSON template, or no template.
- Users can configure output paths cleanly and predictably.
- Existing behavior remains functional and tested.


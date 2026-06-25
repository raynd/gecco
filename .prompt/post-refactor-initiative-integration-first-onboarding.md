# Post-Refactor Initiative: Integration-First Onboarding

> **Status:** ✅ Complete — All phases delivered.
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

## 2. Scope (Phase Execution Order)

### Phase 1 — Template Expansion — ✅ DONE
- Keep existing YAML templates (`minimal`, `default`).
- Add two JSON templates:
  - `minimal-json` (DTCG-compliant JSON)
  - `default-json` (DTCG-compliant JSON)
- Ensure output parity and schema validity between YAML and JSON variants.

### Phase 1.1 — Template Expansion Minor Fixes ✅ DONE

Two small issues from the Phase 1 review were fixed:

1. **CLI help description outdated** — In `packages/artx-create/src/index.ts`, line 24, the template option description still reads `'Template to use (default, minimal)'`. Update to `'Template to use (default, minimal, default-json, minimal-json)'`.

2. **`fontFamily` DTCG array format** — In `packages/artx-create/templates/minimal-json/tokens/typography.tokens.json` (line 8) and the matching root `templates/minimal-json/tokens/typography.tokens.json`, the `fontFamily` value is now the DTCG array form:
   ```json
   "$value": ["system-ui", "-apple-system", "sans-serif"]
   ```
   Apply the same fix to any other `fontFamily` tokens in the `default-json` template if present.

**Exit criteria:** Both fixes applied, lint passes, tests pass.

### Phase 2 — No-Template Mode ✅ DONE
- Add `--no-template` option.
- In this mode:
  - generate config + scripts,
  - do not create token files,
  - include clear onboarding note for user-supplied token sources.

### Phase 3 — Project Modes — ✅ DONE
- Add explicit setup modes:
  - `standalone` (current behavior: create root folder)
  - `integrate` (in-place setup in an existing project)
- In interactive mode:
  - detect existing project files (`package.json`, framework config),
  - suggest `integrate` mode by default when applicable.

### Phase 3.1 — Dead Logic Cleanup ✅ DONE

In `packages/artx-create/src/index.ts` (around line 176 in `runNonInteractive`), both branches of the ternary return the same value:
```ts
projectName: mode === 'integrate' ? '.' : '.',
```
Fixed by simplifying the non-interactive fallback to `projectName: '.'` and leaving a `// TODO` for future positional arg support.

**Exit criteria:** Dead ternary removed or replaced with meaningful logic, lint passes.

### Phase 4 — Configurable Output Paths ✅ DONE
- Extend `artx.config.yaml` with per-target output destinations.
- Add `version: 1` plus `output.paths` support in the Rust config loader.
- `build` and `clean` now honor per-format file paths.
- Existing configs remain backward compatible.

### Phase 5 — Auto-Suggestions for Common Stacks — ✅ DONE
- Heuristic suggestions for output location in:
  - Next.js
  - Nuxt
  - Storybook projects
  - Generic frontend structures
- Suggest only; user always retains final control.

### Phase 5.1 — Output Paths Prompt Hardening ✅ DONE

In `packages/artx-create/src/index.ts`, the interactive flow around `getOutputPathsPrompt` uses a type assertion:
```ts
((await getOutputPathsPrompt(detection, template as TemplateType)) as ProjectOptions['outputPaths'])
```
This works but skips proper cancel handling at the call site. Fix:

Fixed by extracting the result into a variable, checking `p.isCancel()` explicitly, and exiting gracefully on cancel — same pattern used for other prompts in `runInteractive()`.

**Exit criteria:** Cancel from output paths prompt exits cleanly with "Operation cancelled", lint passes.

### Phase 6 — Docs & Polish ✅ DONE
- `artx-create` now prints its version from `package.json`.
- Help text includes `--mode`, `--no-template`, and `--force`.
- README documents standalone, integrate, no-template, and JSON variants.
- Existing behavior remains intact.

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

---

## 7. Recommended Additions (from architecture review)

These items were identified during the Phase 1–8.2 review and should be considered for inclusion:

### 7.1 Watch Mode (`artx watch`)
- Rebuild on token file changes using filesystem watchers.
- Critical for integration DX — users expect live reload during development.
- Scope: new CLI command, no core changes needed.

### 7.2 Diagnostic Command (`artx doctor`)
- Validates config structure and paths.
- Reports framework detection findings (Next.js, Nuxt, etc.).
- Useful for debugging integration issues.

### 7.3 Config Migration Path
- Since `version: 1` is introduced, define behavior for legacy (v0) configs.
- Options: auto-migrate with backup, or error with clear migration instructions.
- Never silently break existing configs.

### 7.4 Monorepo Support
- Many real-world users have tokens in a shared package with consumers in sibling packages.
- Integration mode should support `--root` flag pointing to token source location.
- Config should allow relative paths resolved from a configurable base.

### 7.5 User-Level Config (`.artxrc`)
- Per-user preferences (default format, verbosity, color output) separate from project config.
- Loaded from home directory, merged under project config.
- Lower priority than project config — never overrides project settings.

---

## 8. Post-Refactor Cleanup (housekeeping before this initiative)

✅ **Completed** — All items resolved in the final cleanup commit.

1. ~~**Delete `core/src/domain/dtcg.rs`**~~ — ✅ Done
2. ~~**Remove `ResolvedTokenBatch` type alias**~~ — ✅ Done
3. ~~**Remove or archive `handler_template.rs`**~~ — ✅ Done
4. **Audit `#[allow(dead_code)]`** in domain handlers — deferred (stubs are intentional; handler dead code is acceptable for now).
5. ~~**Update test count references**~~ — ✅ Done (111 tests)

# Schemas & Templates Analysis (Minimal)

> **Date:** 2026-06-22  
> **Scope:** Analysis only

## Confirmed

1. `templates/` is correctly a scaffolding source (`artx init`, `artx-create`).
2. `schemas/` exists as repo contracts/docs, but is not used as runtime validator by `artx validate`.
3. DTCG 2025.10 allows `$extensions` for vendor/tool/team metadata.

## Main gaps found

1. Local `schemas/typography.schema.json` does not match official DTCG 2025.10 typography value schema shape.
2. `schemas/config.schema.json` still expects legacy `source.type` values (`yaml`, `figma`) instead of current `file`.
3. `schemas/scales.schema.json` has root `$type` inconsistency (`dimension` vs actual `number` usage).
4. Breakpoint/viewport conventions are inconsistent (`vps/vpm/...` vs `sm/md/...`).
5. `@raynd/artx-create` ships `dist` only; template source/fallback can drift from root templates.

## Decision needed before refactor

1. Schema role:
   - authoritative runtime validation, or
   - non-authoritative docs/editor contracts.
2. Template source strategy:
   - one canonical source to prevent drift.
3. Convention unification:
   - extension namespace + viewport keys + canonical typography token shape.

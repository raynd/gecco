# Figma Integration Implementation Plan

**Status:** Implemented (Phases 1–6 complete; 2 optional test-fixture items remain — see Test criteria)  
**Start date:** 2026-08-12  
**Owner:** Token pipeline  
**Branch:** `feature/figma-integration`

---

## Overview

Implement a Figma inbound adapter (`artx-adapter-tokens-figma`) as a new implementation of the existing inbound token source port. The adapter fetches Figma variables, maps them to normalized DTCG-compatible token structures, and hands off to the existing domain and outbound pipeline unchanged.

This preserves Artx architecture guarantees: **only inbound changes**, while manifest/stories/output generation behavior remains consistent with current file-based sources.

---

## Architecture Contract

### Hexagonal flow

```text
Figma REST API (external system)
  -> inbound adapter (tokens-figma)
  -> inbound port contract (TokenSource)
  -> domain token processing
  -> outbound adapters (css/scss/js/json/manifest/storybook)
```

### Non-negotiable boundary rules

1. Figma-specific logic stays in inbound adapter crate only.
2. Domain crates must not depend on Figma schema types.
3. Outbound adapters and renderers remain source-agnostic.
4. Figma inbound must produce equivalent internal token graph quality as file inbound.

---

## Configuration Model

`artx.config.yaml` (implemented in Phase 4 — nested under `domains.<name>.source`,
matching the existing per-domain source config shape):

```yaml
domains:
  colors:
    source:
      type: figma
      figma:
        file_key: "mKha9WPkMOTMdTieDrhLIL"
        pat_env: "FIGMA_PAT"
        collections: []            # optional: all when empty
        scope_filter: []           # optional: e.g. ["FONT_SIZE", "GAP"]
        mode_map: {}               # optional: e.g. {"Mode 1":"light","Mode 2":"dark"}
        published_only: false      # optional: local vs published variables endpoint
        mode: null                 # optional: canonical theme to select (e.g. "light"/"dark");
                                    # omit to use each collection's own default mode
        base_url: ""               # optional: override the Figma REST API base URL
                                    # (proxy/enterprise endpoint or test server); empty
                                    # uses the public https://api.figma.com/v1 default
    output:
      directory: colors
      formats: [css, scss, js, json, manifest, storybook]
    subject: color
```

Verified live end-to-end (`artx validate`, `artx build --dry-run`) against the
real Figma file across all six output formats, including `mode: dark`/`mode:
light` selection producing correctly themed CSS custom properties.

### Security policy

- PAT must be sourced via environment variable (`pat_env`), never persisted in config output files.
- PAT must never be logged (including debug mode).
- Error messages must redact token-like substrings.

---

## API Endpoints and Fetch Strategy

Primary endpoint:
- `GET /v1/files/{file_key}/variables/local`

Optional endpoint (feature-gated/config-driven):
- `GET /v1/files/{file_key}/variables/published`

Transport requirements:
- Header: `X-Figma-Token: <PAT>`
- Bounded retry policy on `429` (exponential backoff + max attempts)
- Deterministic parse order for reproducible output

---

## Mapping and Transformation Rules

### Type mapping policy

Use `resolvedType + scopes` as authoritative signal (not naming heuristics):

- `COLOR` -> `color`
- `FLOAT + FONT_SIZE` -> `fontSize`
- `FLOAT + GAP` -> `spacing`
- `FLOAT + CORNER_RADIUS` -> `borderRadius`
- `STRING + FONT_FAMILY` -> `fontFamily`
- `BOOLEAN` -> explicit policy (prefer reject with actionable error unless domain adds support)

### Naming policy

- Convert Figma slash paths (`colors/primary/base`) to nested token groups.
- Normalize segments to existing naming conventions (stable and deterministic).
- Preserve original source name in metadata/extensions for traceability.

### Alias policy

- Convert `VARIABLE_ALIAS` to DTCG reference strings.
- Build alias dependency graph.
- Fail fast on cycles with full cycle path diagnostics (`a -> b -> c -> a`).
- Fail on missing alias targets with clear source variable context.

### Mode policy

- Resolve per-mode values with explicit mapping strategy.
- Deterministic fallback precedence for unmapped modes.
- Document how light/dark and custom modes map into token outputs/extensions.
- **Resolved (Phase 3): modes are never encoded via `ResolvedToken::scope`.**
  `scope` is owned by the CSS/renderer layer for viewport/breakpoint media
  queries (`RenderScope::Responsive { viewport }` keyed against
  `context.viewports`/`context.breakpoints`); reusing it for Figma theme
  names would silently drop non-primary themes from rendered output. Instead,
  `FigmaTransformer::transform_all_modes()` produces one complete,
  independent `TokenRegistry` per theme (collections with a single mode are
  included, using their default value, in every theme's registry — so each
  registry is a full drop-in replacement). `available_modes()` returns only
  canonical theme names for collections with >1 mode; `mode_map` (raw Figma
  mode name → canonical name) is applied via
  `FigmaTransformer::with_mode_aliases()`, falling back to normalized
  raw names when unmapped. Fan-out of multiple registries into separate
  config domains/outputs is a CLI/config-layer concern (Phase 4).

---

## Implementation Phases

### Phase 1 — Adapter Skeleton and API Client

- Create `crates/adapters/inbound/tokens-figma`
- Implement authenticated client for local variables endpoint
- Add request/response schema types
- Add retry/backoff, timeout handling, and structured errors

### Phase 2 — Transform Layer

- Implement Figma -> normalized token graph mapper
- Implement scope-driven type mapping table
- Implement deterministic name normalization
- Preserve source metadata in extensions

### Phase 3 — Alias and Mode Resolution

- Build alias graph and cycle detection
- Resolve alias chains and mode values deterministically
- Emit diagnostic errors with exact offending paths

### Phase 4 — CLI and Config Integration ✅

- Wire adapter through existing inbound port registration — `build.rs`/`validate.rs`
  dispatch on `domain.source.source_type == Figma` to
  `artx_adapter_tokens_figma::fetch_and_transform`, reusing the same
  resolve/evaluate/render pipeline as file sources.
- Add/extend CLI source selection and figma config handling — `source.figma.*`
  schema added to `config.rs` (`file_key`, `pat_env`, `collections`,
  `scope_filter`, `mode_map`, `published_only`, `mode`).
- Validate config (`file_key`, `pat_env`) with actionable errors —
  `resolve_domain` fails fast with a clear message when `source.type: figma`
  is missing its `source.figma` block or required fields; `artx validate`
  additionally checks the `pat_env` environment variable is set and performs
  a full live fetch+transform+resolve to surface auth/schema errors before
  `build`.
- `collections`/`scope_filter` allow-lists implemented in
  `FigmaTransformer::with_options` (empty means "no restriction").
- `mode` (optional per-domain canonical theme selection, e.g. `"dark"`) wired
  through to `FigmaTransformer::transform_for_mode`; omitted `mode` uses each
  variable's collection default (Phase 2 behavior), preserving the
  scope/viewport separation from Phase 3.

### Phase 5 — Parity Verification and Examples (implemented)

- Added `examples/storybook-figma/` as the parity example: a copy of
  `examples/storybook-dtcg/` with only the `colors` domain's `source`
  changed from `type: file` to `type: figma`. `typography` and `spacing`
  remain file-based and byte-for-byte identical to `storybook-dtcg`.
- Confirmed manifest schema/shape parity programmatically: both examples'
  `colors.manifest.json` share identical top-level keys, group keys, and
  per-token keys (`cssVar`, `description`, `name`, `properties`, `wcag`).
- Verified live end-to-end: `pnpm install`, `pnpm artx:build`, and
  `pnpm build-storybook` all succeed against the real Figma file, with the
  compiled Storybook JS bundle embedding the live-fetched hex values.
- Verified `mode: light` vs `mode: dark` correctly swaps the whole palette
  (e.g. `color.background` `#ffffff` ↔ `#0a0a0a`) with only a one-line
  config change.
- **Found and fixed a real bug during this verification**: the file's
  `Color Semantic` collection's variables alias into a separate `Color
  Primitives` collection. Configuring `collections: ["Color Semantic"]`
  (the natural allow-list for "only emit semantic tokens") left those
  alias targets unresolved-but-referenced tokens that, if the target
  collection was *also* allow-listed to satisfy the resolver, both leaked
  as extra top-level tokens **and** collided under the CSS naming
  template (multiple primitives normalizing to the same last path
  segment, e.g. `.../100` from five different primitive scales, produced
  five colliding `--ds-color-100-value` declarations). Fixed in
  `FigmaTransformer::transform_value`: when an alias's target variable
  fails the configured `collections`/`scope_filter` allow-list, its
  literal value is now recursively inlined (bounded by `MAX_ALIAS_DEPTH`)
  instead of leaving a `"{path}"` reference to a token that will never
  exist in the output registry. Added a regression test
  (`alias_to_filtered_out_collection_inlines_literal_value`) and 30→31
  crate tests all green.
- Optional `examples/minimal-figma/` not added — not required to satisfy
  the parity acceptance criteria and would duplicate `storybook-figma`'s
  coverage without adding signal.

### Phase 6 — Documentation and Operations (implemented)

- Added `docs/src/content/docs/adapters/figma.mdx`: full Figma adapter
  reference (config fields, PAT setup/rotation, rate-limit/retry behavior,
  supported scopes/types matrix with explicit unsupported-type error policy,
  collections/alias-inlining explanation, mode/theme handling, a
  troubleshooting table, and a link to `examples/storybook-figma`). Added to
  the docs sidebar under "Renderer & Consumer Integrations". Docs site build
  verified locally (`pnpm build` in `docs/`, all 45 pages including the new
  page built successfully).
- Extended `docs/src/content/docs/cli/configuration.mdx`'s source field
  table: `type: figma` is no longer "reserved for future support" and now
  links to the new adapter page; added a `figma` field row.
- Extended `packages/artx-cli/README.md` with a "Figma source" config
  example, PAT export instructions, and links to the docs page and the
  example project.

---

## Acceptance Criteria

### Core architecture criteria

- [x] Figma integration is implemented as an inbound adapter behind the existing inbound port.
- [x] Domain and outbound crates require no Figma-specific dependencies.
- [x] Existing non-Figma token workflows remain unchanged.

### Security and reliability criteria

- [x] PAT is read from environment variable configured by `pat_env`; no plain PAT required in committed config.
- [x] PAT is redacted from logs and error messages.
- [x] 401/403/404/429/network timeout errors produce explicit, actionable messages.
- [x] 429 responses use bounded retry with exponential backoff.

### Mapping and correctness criteria

- [x] Scope-driven mapping table is implemented and documented.
- [x] Variable aliases map to valid DTCG references.
- [x] Alias cycle detection fails with explicit cycle path diagnostics (caught by the domain resolver; see `circular_alias_chain_is_caught_by_domain_resolver` test).
- [x] Missing alias targets fail with source context (see `alias_to_missing_target_fails_with_context` test).
- [x] Mode mapping and fallback behavior are deterministic and documented.
- [x] Output ordering is deterministic across repeated runs.

### Parity criteria (critical)

- [x] Figma inbound can act as a drop-in replacement for file inbound at pipeline level.
- [x] Manifest output structure from Figma inbound matches existing manifest schema/shape (verified programmatically against `examples/storybook-dtcg` in Phase 5).
- [x] Storybook story generation behavior from Figma inbound matches existing story generation contract (verified via `examples/storybook-figma` — same story/UI components, same manifest-driven data flow).
- [x] Output formats (css/scss/js/json/manifest/storybook) remain available with same CLI UX.

### Example criteria

- [x] Add `examples/storybook-figma/` with same features and behavior as `examples/storybook-dtcg/`.
- [x] In the Figma example, only inbound source configuration differs.
- [x] Example includes runnable instructions and expected output artifacts (see its `README.md`).

### Test criteria

- [x] Unit tests cover client, mapping, alias resolution, mode handling, and error redaction.
- [x] Integration tests cover fetch -> transform -> domain -> render pipeline (verified live end-to-end via `artx validate`/`artx build --dry-run`, and via full `examples/storybook-figma` build + Storybook static build).
- [x] Contract/parity tests compare file inbound vs figma inbound output shape for equivalent fixtures (manifest key-shape comparison between `storybook-figma` and `storybook-dtcg`; see Phase 5 notes).
- [ ] Fixture-based tests use sanitized API payloads committed to repository.

### Documentation criteria

- [x] CLI/config docs include figma source fields and examples (`cli/configuration.mdx`, `packages/artx-cli/README.md`).
- [x] Adapter docs include supported scopes/types matrix and unsupported behavior (`adapters/figma.mdx`).
- [x] Troubleshooting docs cover auth failures, rate limits, missing file key, and alias errors (`adapters/figma.mdx` troubleshooting table).

---

## Risks and Mitigations

- **Figma schema drift** -> pin typed deserialization + unknown field tolerant parsing.
- **Ambiguous scope/type mapping** -> codified mapping matrix + golden tests.
- **Alias complexity** -> graph-based resolver + cycle diagnostics.
- **Output regressions** -> parity tests + snapshot validation.
- **Credential leakage** -> env-only PAT + redaction tests.

---

## Out of Scope (initial increment)

- Figma OAuth multi-user flow (PAT only initially)
- Bidirectional sync back to Figma
- Non-variable design assets (components, styles metadata beyond required token mapping)

---

## Initial Milestone Definition

Milestone 1 is complete when:

1. `source.type=figma` fetches local variables from the configured file key.
2. Variables are transformed into normalized token graph through inbound adapter.
3. Existing pipeline generates manifest + Storybook artifacts successfully.
4. `examples/storybook-figma/` builds and demonstrates parity behavior.
5. Contract/parity tests pass in CI.


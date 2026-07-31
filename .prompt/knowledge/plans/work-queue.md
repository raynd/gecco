# Work Queue

## Today — 2026-07-14

### doing
- **Epic: Hexagonal restructure to two-domain platform (tokens + components).**
  Refactor the `artx-cli` workspace into strict ports-and-adapters crates using
  the `artx-<layer>-<role>-<subject>` convention.
  - [x] Phase 0 — scaffold + guardrails
  - [x] Phase 1 — extract ports
  - [x] Phase 2 — split core into domain-tokens
  - [x] Phase 3 — migrate inbound adapters
  - [x] Phase 4 — migrate outbound adapters
  - [x] Phase 5 — rewire CLI as composition root
  - [ ] Phase 6 — component domain (new capability)
  - [ ] Phase 7 — verification + docs

### Decision baseline (accepted)
- **Two pure domains**: `artx-domain-tokens` (existing token logic) and
  `artx-domain-components` (new UI component AST). Domains never depend on each
  other; cross-domain composition happens in the CLI.
- **Ports split by direction**: `artx-port-inbound` (source/reader traits),
  `artx-port-outbound` (render + sink + publish/report traits). `sink` is one of
  several outbound ports, so `outbound` is the umbrella (not `sink_ports`).
- **Naming convention**: every crate `artx-<layer>-<role>-<subject>`; directories
  group by layer/direction; no redundant `_adapter` suffix; role nouns
  (`tokens`/`components`/`render`/`sink`) with tech/target as trailing subject.
- **Dependency rules** (compiler-enforced via Cargo.toml): domain→nobody,
  ports→domain only, adapters→ports only (never each other, never cli),
  cli→everything (DI/composition root).
- **Outbound contract unchanged**: CSS/SCSS/JS/JSON/manifest/storybook output must
  stay byte-stable across the restructure (parity tests guard this).
- **Legacy parser/generator** become inbound adapters
  (`artx-adapter-tokens-file`, `artx-adapter-tokens-preset`).

### todo

#### Phase 4 — migrate outbound adapters
- `crates/renderer/{css,scss,js,json,manifest,storybook}` →
  `artx-adapter-render-*` (implement `TokenRenderer`).
- Add `artx-adapter-sink-fs` (implements `FileSink`); move CLI file-write logic
  behind it.

#### Phase 5 — rewire CLI as composition root
- Update `artx-cli` deps to the new crate names; bind concrete adapters to ports
  via DI in the command handlers.
- Keep the clap surface + `artx.config.yaml` schema stable.
- Green: `cargo test --workspace`, `cargo build --release`, output parity vs Phase 0.

#### Phase 6 — component domain (new capability) — ✅ COMPLETE
- ✅ Define `artx-domain-components` AST: component, props, states, slots, variants,
  token bindings (references into resolved tokens via ports, not a direct dep).
- ✅ Add `artx-adapter-components-json` (spec JSON → `ComponentSpecSource`).
- ✅ Add `artx-adapter-render-react` (AST → TSX) and `artx-adapter-render-hbs`
  (AST → Handlebars + Zag.js binder).
- ✅ Add `component` CLI command(s) + config surface; docs updated.

#### Phase 7 — verification + docs
- Parity + unit tests per crate boundary; dependency-rule check (deny illegal deps).
- Update `docs/` (architecture, crate map, config) and `.prompt` architecture docs.
- Update `schemas/` for component spec + component output config.
- ✅ Add `component` CLI command(s) + config surface; basic integration with Container DI.

#### Phase 7 — verification + docs — IN PROGRESS
- Parity + unit tests per crate boundary; dependency-rule check (deny illegal deps).
- Update `docs/` (architecture, crate map, config) and `.prompt` architecture docs.
- Update `schemas/` for component spec + component output config.

#### Phase 7 — verification + docs
- Parity + unit tests per crate boundary; dependency-rule check (deny illegal deps).
- Update `docs/` (architecture, crate map, config) and `.prompt` architecture docs.
- Update `schemas/` for component spec + component output config.

### blocked
- None.

### done
- **Naming/architecture convention accepted** (2026-07-14): `artx-<layer>-<role>-<subject>`,
  two-domain hexagon, direction-split ports, compiler-enforced dependency rules.
  Documented across `architecture/01..06` + `04-crate-map.md` file-move map.
- **Storybook example: per-set token folders + resolver responsive** (2026-07-14):
  reorganized `examples/storybook/tokens/` into one folder per set
  (`breakpoints/`, `colors/`, `spacing/`, `typography/`); numeric-ordered
  `vp-<N>-<label>` naming; added responsive spacing (resolver + `spacing-responsive`
  domain + story). All domains validate/build; Storybook + biome clean. (`c0e9918`)
- **Typography-scale presets: DTCG resolver responsive sets** (2026-07-14): added a
  `tokens/` set (resolver + 6 viewport files) to all 8 `@artx/typography-scale-*`
  packages; renamed `responsive/`→`tokens/`, `tokens.json`→`scale.json`, dropped the
  YAML duplicate; updated `package.json` exports/files + READMEs. All 8 resolvers
  validate; verified per-viewport CSS. (`4531d53`, `a976620`)
- **DTCG 2025.10 resolver engine** (file/mode responsive) implemented, wired into
  config/build/validate, tested, documented. (`c0e9918`)
- DTCG strict-alignment rollout (schema + parser hard-fail on object dimensions +
  example migration) — see prior archive below.
- **Phase 5 — CLI Composition Root Complete**: Rewired CLI to use Container-based DI, removed
  all concrete adapter references from command logic, enforced strict Hexagonal Architecture with
  compiler-enforced dependency rules. All commands now inject port implementations via the Container.
  (`current_state`)
- **Phase 6 — Component Domain Implementation Complete**: Implemented full component AST in `artx-domain-components`,
  created JSON inbound adapter and React/Handlebars outbound renderers, added CLI command with proper DI integration.
  Components reference tokens via ports without direct dependencies. All adapters follow Hexagonal Architecture principles.
  (`current_state`)

---

## Archive — DTCG strict-alignment rollout (completed)

- `schemas/breakpoints.schema.json` dimension migrated to scalar string pattern.
- Parsers HARD-FAIL on object-form dimension/number `$value`; DTCG alias strings
  pass through for the resolver. Focused unit tests added.
- Example token migration: `examples/minimal`, `packages/artx-website`,
  `examples/storybook` moved to scalar dimensions + file/mode responsive.
- Config model/schema gained `source.overrides` (ordered override-file merges).
- Known follow-up: composite typography sub-property alias resolution
  (`{font.family.sans}` inside a `typography` `$value`) is a not-yet-rendered path.

ok## Queue rules (solo mode)
- Keep this file rolling (no sprint cadence required).
- Prioritize the top epic in `doing`; work phases in order.
- Move completed items to `done` with short outcome text + commit SHA.
- Archive older entries when this file gets long.

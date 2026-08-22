# CLI Refactoring Plan — `build.rs` Split + Best-Practice Proposals

> **Status:** Proposal (planning only — no code changes yet)
> **Owner:** Core maintainers
> **Last verified:** 2026-08-22
> **Scope:** `packages/artx-cli/crates/cli/` (the composition root crate)
> **Guardrail:** Preserve the hexagonal boundaries. Domains stay pure (zero I/O);
> ports stay trait-only; adapters depend only on ports; the CLI is the only place
> that wires concrete adapters to ports. No change here may pull an I/O dependency
> into a domain or create an adapter→adapter edge.

---

## 1. Goals

1. **Split `commands/build.rs` (531 LOC, 21 symbols) into small, single-responsibility
   modules** so each pipeline stage is independently readable and unit-testable.
2. **Remove cross-command duplication** that currently lives in `build.rs`,
   `validate.rs`, and `generate.rs` (domain selection, Figma option building,
   source parsing, scale-ratio resolution, DTCG nested serialization).
3. **Restore "all I/O through adapters" consistency** — the generation path writes
   files with `std::fs` directly, bypassing the `FileSink` port.
4. **Add test coverage** to the logic that today lives untested inside `build.rs`.
5. **Keep every step green** — the refactor is a series of behavior-preserving moves
   guarded by `cargo test --workspace` and `tests/output_parity.rs`.

Non-goals: no public CLI surface changes (command names, flags, output bytes stay
identical — `output_parity.rs` enforces this), no config schema changes, no new
adapters.

---

## 2. Current state of `build.rs` (function inventory)

| Line     | Symbol                                 | Role                                                       | Pipeline stage |
| -------- | -------------------------------------- | ---------------------------------------------------------- | -------------- |
| L32      | `MIN_TYPOGRAPHY_STEPS`                 | const (duplicated in `validate.rs` L20)                    | —              |
| L35-47   | `BuildOptions`                         | command options                                            | entry          |
| L50-80   | `execute`                              | domain selection + loop                                    | orchestration  |
| L83-211  | `build_domain`                         | **god function (~128 LOC)**                                | orchestration  |
| L213-255 | `run_generation`                       | scale → YAML token file (pre-step)                         | generate       |
| L257-284 | `parse_domain_source`                  | file/resolver → `TokenRegistry`                            | ingest         |
| L289-324 | `fetch_figma_registry`                 | Figma API → `TokenRegistry`                                | ingest         |
| L326-332 | `resolve_scale_ratio`                  | preset name / number → `f64` (duplicated in `validate.rs`) | generate       |
| L334-339 | `ensure_supported_generation_strategy` | strategy guard                                             | generate       |
| L341-350 | `ensure_minimum_typography_steps`      | steps guard (duplicated in `validate.rs`)                  | generate       |
| L352-360 | `serialize_generated_batch`            | `TokenRegistry` → nested YAML                              | generate       |
| L362-408 | `insert_generated_token`               | nested YAML tree builder                                   | generate       |
| L410-421 | `token_value_to_yaml`                  | `TokenValue` → YAML scalar                                 | generate       |
| L423-461 | `load_breakpoints`                     | resolve breakpoint tokens → map                            | context        |
| L463-499 | `resolve_viewport_order`               | ordered viewport list                                      | context        |
| L501-509 | `resolve_viewport_aliases`             | viewport → alias map                                       | context        |
| L511-531 | `parse_length_value`                   | `"16px"`/`"1rem"` → `f64`                                  | context        |

`build_domain` currently interleaves nine distinct concerns in one body:
generation pre-step → ingest (figma|file) → resolve+evaluate → naming → breakpoints
→ render context → handler processing → projection/empty-check → viewport order+aliases
→ typography metadata → per-format render loop.

---

## 3. Proposed module structure

Convert `commands/build.rs` into a command **module**:

```
crates/cli/src/commands/
├── build/
│   ├── mod.rs        # BuildOptions, execute, build_domain (orchestrator only)
│   ├── generation.rs # run_generation + scale/ratio/strategy/steps guards + YAML batch serializer
│   ├── source.rs     # parse_domain_source + fetch_figma_registry (ingest → TokenRegistry)
│   └── viewport.rs   # load_breakpoints, resolve_viewport_order, resolve_viewport_aliases, parse_length_value
├── mod.rs            # unchanged; `pub mod build;` now resolves to build/mod.rs
├── ...
```

Rationale for the three sub-modules — each maps to a pipeline stage and is
self-contained:

- **`generation.rs`** — the "preset → token file" subsystem. It is a pre-step that
  runs _before_ the main pipeline and is not needed by `source`/`viewport`. It also
  owns the YAML nested-DTCG serialization. (~200 LOC)
- **`source.rs`** — the ingest step. Both variants produce a raw `TokenRegistry`;
  they share the "requires config-or-resolver" contract and the override-merge loop.
  (~70 LOC)
- **`viewport.rs`** — the responsive-context step. Everything needed to build
  `RenderContext.viewports` / `viewport_aliases` / `breakpoints`. Pure, no I/O
  except `load_breakpoints` (which reads via the `TokenSource` port). (~120 LOC)
- **`mod.rs`** — `build_domain` becomes a thin sequence of stage calls:
  `ingest → resolve → process(handlers) → context → render/sink`. (~150 LOC)

Each sub-module gets a `#[cfg(test)] mod tests` so the extracted logic is unit
tested where it lives.

---

## 4. Detailed extraction map

| From `build.rs`                        | → moves to                                    | Notes                                                      |
| -------------------------------------- | --------------------------------------------- | ---------------------------------------------------------- |
| `MIN_TYPOGRAPHY_STEPS`                 | `generation.rs` (or a shared `consts`)        | de-duplicate vs `validate.rs` — see §6.3                   |
| `BuildOptions`                         | `build/mod.rs`                                | entry options                                              |
| `execute`                              | `build/mod.rs`                                | delegate domain selection to shared helper (§6.1)          |
| `build_domain`                         | `build/mod.rs`                                | thin orchestrator; each stage calls into sub-modules       |
| `run_generation`                       | `generation.rs`                               | route its file write through `FileSink` (§6.5)             |
| `resolve_scale_ratio`                  | `generation.rs` → re-export for `validate.rs` | de-duplicate (§6.3)                                        |
| `ensure_supported_generation_strategy` | `generation.rs`                               |                                                            |
| `ensure_minimum_typography_steps`      | `generation.rs`                               | de-duplicate (§6.3)                                        |
| `serialize_generated_batch`            | `generation.rs`                               | consolidate with `generate.rs` JSON path (§6.4)            |
| `insert_generated_token`               | `generation.rs`                               |                                                            |
| `token_value_to_yaml`                  | `generation.rs`                               |                                                            |
| `parse_domain_source`                  | `source.rs`                                   | merge with `validate.rs::parse_and_merge_sources` (§6.2)   |
| `fetch_figma_registry`                 | `source.rs`                                   | use shared `FigmaSourceConfig::to_source_options()` (§6.2) |
| `load_breakpoints`                     | `viewport.rs`                                 |                                                            |
| `resolve_viewport_order`               | `viewport.rs`                                 |                                                            |
| `resolve_viewport_aliases`             | `viewport.rs`                                 |                                                            |
| `parse_length_value`                   | `viewport.rs`                                 | harden sentinel (§6.6)                                     |

After extraction, `build_domain` reads as:

```rust
fn build_domain(container, name, domain, config, options, sink) -> Result<()> {
    generation::run_generation(container, sink, &domain.generate, &domain.source)?; // pre-step
    let raw = source::ingest(container, domain)?;            // figma | file/resolver + overrides
    let resolved = resolve_and_evaluate(raw)?;               // aliases + expressions
    let naming = TokenNaming::new(...);
    let context = viewport::build_context(config, domain, &resolved, &naming)?;
    let processed = process_handlers(container, name, resolved, &naming, options);
    if viewport::project_and_check(&resolved).is_empty() { return Ok(()); }
    render_all(container, &processed, &naming, &context, domain, options, sink)?;
    Ok(())
}
```

**Option — `BuildContext` struct** (medium effort, optional): collapse the
6-7 parameters passed to `build_domain` into a small `BuildContext { container,
config, domain, options, sink }` to reduce signature noise. Defer unless the
extraction above leaves `build_domain` still wide.

---

## 5. Phased rollout (each phase = green `cargo test --workspace`)

- **Phase 1 — `generation.rs`** (lowest risk, most isolated): move the generation
  block out; re-export `resolve_scale_ratio`. Update `build/mod.rs` calls. Run
  `cargo test` + `output_parity`.
- **Phase 2 — `viewport.rs`**: move the four viewport helpers; add unit tests for
  `resolve_viewport_order` (order + dedup + breakpoint sort) and
  `parse_length_value` (px/rem/em + unparseable).
- **Phase 3 — `source.rs`**: move `parse_domain_source` + `fetch_figma_registry`;
  introduce `FigmaSourceConfig::to_source_options()` and use it in both
  `source.rs` and `validate.rs`.
- **Phase 4 — slim `build_domain`**: after 1–3, rewrite the orchestrator as the
  stage-sequence sketch in §4. Confirm `output_parity.rs` still byte-matches.
- **Phase 5 — cross-command de-dup** (§6.1–6.3): shared domain-selection helper,
  shared source parse/merge, shared consts.
- **Phase 6 — tests**: land unit tests for the moved units; consider a small
  `build` integration test in `tests/` exercising a real config → rendered output.

Order matters: extract pure/isolated blocks first (Phases 1–3), then the
orchestrator (Phase 4), then cross-cutting dedup (Phase 5). Every phase is
independently mergeable and test-guarded.

---

## 6. CLI-wide best-practice proposals

### 6.1 Duplicate domain-selection logic (build/validate/clean)

`build.rs::execute`, `validate.rs::execute`, and `clean.rs::execute` each
re-implement "select one domain or all; bail on unknown; bail if empty." Extract:

```rust
// commands/mod.rs or commands/shared.rs
pub fn select_domains(config: &Config, filter: &Option<String>)
    -> Result<Vec<(&String, &DomainConfig)>>;
```

Removes ~15 LOC × 3 and unifies the "Available: …" error message.

### 6.2 Duplicate Figma option construction + source parse/merge

- `FigmaSourceOptions { … }` is built identically in `build.rs::fetch_figma_registry`
  and `validate.rs::validate_domain`. Add to the CLI `config` module:
  ```rust
  impl FigmaSourceConfig {
      pub fn to_source_options(&self) -> artx_adapter_tokens_figma::FigmaSourceOptions;
  }
  ```
  (CLI layer is the correct place — it may depend on adapters.)
- `build.rs::parse_domain_source` and `validate.rs::parse_and_merge_sources` are the
  same "resolve config-or-resolver + merge overrides" step. Collapse into one
  `source::ingest(container, domain)` used by both (Phase 3 already introduces it).

### 6.3 Duplicate constants / helpers

- `MIN_TYPOGRAPHY_STEPS` in both `build.rs` and `validate.rs` → one definition
  (shared `consts` or the domain), imported by both.
- `resolve_scale_ratio` logic is inlined in `validate.rs::validate_generate_config`
  (`preset_ratio().or_else(parse::<f64>())`) and defined in `build.rs` → import the
  shared `generation::resolve_scale_ratio`.
- `ensure_minimum_typography_steps` vs the min-steps block in
  `validate_generate_config` → share one guard.

### 6.4 Duplicate DTCG nested serialization

`generate.rs` (`serialize_json` / `serialize_yaml` / `build_nested_value` /
`insert_token`) and `build.rs` (`serialize_generated_batch` /
`insert_generated_token` / `token_value_to_yaml`) are two parallel
"flatten `TokenRegistry` → nested DTCG object" implementations. Extract a single
`serialize_dtcg_nested(batch, format: Json|Yaml) -> Result<String>` (shared module
or a tiny dedicated adapter). This also de-risks byte-differences between the
generate and build paths.

### 6.5 Generation path bypasses the `FileSink` port (architecture consistency)

`build.rs::run_generation` (L243-252), `generate.rs` (L103), and `convert.rs`
(L91) write files with `std::fs` directly, bypassing the `FileSink` port that the
rest of the pipeline uses. Route these through `FileSink` (`ensure_dir` + `write`)
so all I/O flows through adapters — consistent with the hexagonal contract and the
parity test. (`init.rs` scaffolding is a reasonable exception; note it explicitly.)

### 6.6 `parse_length_value` sentinel fragility

Unparseable values fall back to `f64::MAX` and sort last (L483-490, L511-531).
Return a typed result / a dedicated ordering key (e.g. `Result<f64>` or a
`SortKey` that puts unknowns last explicitly) rather than reusing `f64::MAX` as a
sentinel — clearer intent, no accidental tie behavior.

### 6.7 Dead code behind `#[allow(dead_code)]`

- `config.rs::load_from`, `Config::get_domain`, `Config::has_domain`
- `component.rs` `ComponentOptions.output` / `.format` fields
  Either wire them in or remove them. `component.rs` is a Phase-6 stub (its
  `parse_component_spec` returns an empty spec) — flag it as "component pipeline not
  wired end-to-end," not a refactor target here.

### 6.8 Unused `container` params

`generate.rs::execute(_container)`, `clean.rs::execute(_container)`,
`init.rs::execute(_container)` take a `Container` they don't use. Either use it
(e.g. route their writes through `FileSink`, per §6.5) or drop the parameter.

### 6.9 `main.rs::run` match ergonomics

Each arm duplicates `let config = config::load()?; <cmd>::execute(&container, &config, opts)`.
A small builder or a `Command` trait (`fn run(&self, &Container) -> Result<()>`)
would remove the repetition and make adding commands mechanical. Low priority.

### 6.10 `build_domain` shadowing + ad-hoc dry-run header

`let context = RenderContext { … }` then `let mut context = context;` (L118→161) can
be a single construction. The `if num_formats > 1 { print header }` (L186) is fine
but could move into a small `render_all` helper. Cosmetic; fold into Phase 4.

---

## 7. Testing strategy

- **Unit tests** travel with the extracted code: `generation`, `viewport`
  (`resolve_viewport_order` dedup/order + `parse_length_value` units), and
  `source` (config-or-resolver + override merge).
- **Integration**: `tests/output_parity.rs` is the byte-stability guard — it must
  stay green after every phase. Add one `tests/build_integration.rs` that runs a
  real `artx.config.yaml` fixture through `build_domain` for a `css` + `manifest`
  pair and asserts output paths/bytes.
- **Command-level**: the existing per-command `#[cfg(test)] mod tests` (options
  construction) stay; add a `select_domains` unit test (one domain / all / unknown /
  empty).

---

## 8. Acceptance criteria

- [ ] `commands/build.rs` no longer exists; `build/` has `mod.rs`, `generation.rs`,
      `source.rs`, `viewport.rs`, each ≤ ~200 LOC.
- [ ] `build_domain` is a stage-sequence orchestrator; no stage logic inlined.
- [ ] Zero cross-command duplication for: domain selection, Figma options, source
      parse/merge, scale-ratio resolution, min-steps, MIN_TYPOGRAPHY_STEPS.
- [ ] All file writes go through `FileSink` (except explicitly-noted `init` scaffold).
- [ ] `cargo test --workspace` green; `tests/output_parity.rs` byte-identical.
- [ ] No hexagonal boundary violation (no I/O in domains, no adapter→adapter edge).
- [ ] No public CLI change: commands, flags, and output bytes unchanged.

## 9. Risks & mitigations

| Risk                                                       | Mitigation                                                                  |
| ---------------------------------------------------------- | --------------------------------------------------------------------------- |
| Behavior drift during moves                                | Phase-by-phase; `output_parity.rs` after every phase                        |
| `to_source_options` centralization changes Figma behavior  | Byte-compare generated tokens before/after; cover with a Figma fixture test |
| Routing generation writes through `FileSink` changes paths | Assert exact output path in `build_integration.rs`                          |
| `parse_length_value` change reorders viewports             | Pin expected order in a `viewport` unit test before/after                   |
| Scope creep                                                | Strict non-goals in §1; no config/schema/adapter changes                    |

## 10. Out of scope (note, do not do in this plan)

- `component.rs` end-to-end wiring (Phase 6 follow-up).
- New output formats / adapters.
- `TokenRegistry::resolve_all()` convenience method (a _domain_ change — separate plan).
- `main.rs` command-trait redesign (nice-to-have, §6.9, independent).

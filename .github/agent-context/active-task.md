# Architecture status and open work

The migration baseline is `ad98381` (`v4.0.3`). Use the [migration
ledger](../../docs/architecture/technology-migration.md) for before/after paths,
the [dependency graph](../../docs/architecture/dependency-architecture.md)
for actual Cargo and pnpm edges, and [ADR 0010](../../docs/decisions/0010-engine-assembly.md)
for ownership and retirement decisions. [ADR 0011](../../docs/decisions/0011-port-and-adapter-directions.md)
describes the current inbound/outbound layout. Historical phase audits are not
the current crate map.

The Git root owns neither package manager: use `rust/Cargo.toml` and
`pnpm --dir nodejs`. The independent Storybooks and sandbox retain their own
lockfiles. Repository hooks live under `scripts/git-hooks/`.

- `TokenEngine` wires build, validate, generate, convert and clean.
  `ComponentEngine` wires experimental Button compilation. The CLI drives
  both; neither engine depends on the other. The versioned catalog, not
  DTCG processing code, crosses this boundary.
- File and Figma ingestion, scale generation, rendering and delivery are
  implemented. Build may materialize Figma DTCG even in dry-run; selected
  domain validation must not. Use offline tests or the committed snapshot;
  a live Figma build requires authorization and may overwrite tracked inputs.
- Button and Input values are authored in the token engine's
  [reference fixture](../../docs/specifications/component-tokens.md).
  Only Button has a reference spec for React, Handlebars and native HTML.
  The hand-authored research sandbox is not generated output.

## Known limitations

- Catalog v1 projects strings, not lossless compound DTCG. Static nested
  non-color paths can be interpreted as implicit viewport paths; do not
  change this without accounting for existing path-based responsive inputs.
- Build looks up bare renderer format names, not all registered
  `domain|format` keys. Handler fail-open behavior, dry-run source writes and
  non-transactional output are existing policies, not goals for new use cases.
- Full scaffold smoke checks previously exposed mismatches in typography
  templates (object dimensions or mixed font roots), and unresolved
  Handlebars output-path sections in Rust `init`. Neither initialization
  workflow was replaced by the engine extraction.
- Additional component targets, Penpot, token publishing, an agent harness
  and UI composition are future capabilities. Do not create placeholder
  ports or engines for them.

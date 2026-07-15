# 02 — Hexagonal Architecture Principles

## Architectural style

Artx follows a strict **ports-and-adapters** model with **two pure domains**:

- **Domains** (`core/*`): pure business logic and data structures — DTCG tokens
  (`artx-domain-tokens`) and UI component specs (`artx-domain-components`). Zero I/O.
- **Ports** (`ports/*`): trait contracts, split by direction (`inbound`/`outbound`).
- **Inbound adapters** (`adapters/inbound/*`): drivers that read external input
  (files, presets, APIs) and produce domain values.
- **Outbound adapters** (`adapters/outbound/*`): driven adapters that take domain
  values and render/persist them (CSS, code, filesystem).
- **CLI** (`artx-cli`): the composition root — dependency-injects concrete
  adapters into the domain flow at runtime.

## Dependency rules (enforced in Cargo.toml)

These rules keep the hexagon clean and are the acceptance criteria for the
refactor:

1. **Domains depend on nobody outside `core/`.** `artx-domain-tokens` and
   `artx-domain-components` contain pure logic and types only. No adapter, no
   port, no I/O crate may appear in their `[dependencies]`.
2. **Ports depend only on their domain(s).** A port crate imports domain types to
   express them in trait signatures — nothing else.
3. **Adapters depend only on ports** (to implement outbound traits or call
   inbound ones). **Adapters must not depend on each other**, and must not depend
   on `cli`.
4. **CLI depends on everything.** It is the only crate allowed to know concrete
   adapters, binding them to domain ports in DI style.

Direction of the dependency arrows always points **inward** toward the domains.

## Design rules

- Core logic must never read files or make network calls.
- Serialization (`serde`) is an adapter concern, not a domain concern.
- New formats/sources/frameworks are added by writing an adapter that implements
  a port — never by editing a domain.
- Two domains stay independent: tokens do not import components and vice versa.
  Cross-domain composition (e.g. a component consuming resolved tokens) happens
  in the CLI orchestration layer, via ports.

## Key boundary model

After a domain value is constructed (a resolved `TokenRegistry`, or a parsed
component AST), all downstream processing is **source-agnostic**. This keeps
domain computation stable regardless of where the input came from (YAML, JSON,
Figma) or where the output goes (CSS, React, Handlebars).

## Why this matters

- long-term maintainability as the surface grows to component codegen
- testability: each domain and adapter is unit-testable in isolation
- multi-target output from one engine without domain rewrites
- a compiler-enforced architecture — illegal dependencies fail the build

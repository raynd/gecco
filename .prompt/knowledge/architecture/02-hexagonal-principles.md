# 02 — Hexagonal Architecture Principles

## Architectural style

`artx-cli` follows a ports-and-adapters model:

- **Core domain**: token processing business logic
- **Inbound adapters**: source ingestion + command entrypoints
- **Outbound adapters**: renderers, sinks, publishers (current + future)

## Design rules

- Core logic must not depend on concrete I/O implementations.
- Adapters implement ports defined in core.
- Contract boundaries are explicit in types and traits.
- New formats/sources are added by implementing ports, not rewriting domain flow.

## Why this matters

- supports long-term maintainability
- improves testability (core can be tested independent of filesystem/network)
- enables multi-product output targets from the same token processing engine

## Key boundary model

After token normalization/registry creation, processing is **source-agnostic**.
This keeps domain computation stable regardless of where tokens come from.


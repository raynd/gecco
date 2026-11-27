---
name: gecco-token-pipeline
description: Change or investigate Gecco DTCG tokens, Figma or file ingestion, aliases, viewports, token rendering, or generated artifacts.
---

# Gecco token pipeline

1. Trace the configured domain end to end: source, normalization, alias and
   expression resolution, domain handler, renderer selection and output sink.
   See `.github/agent-context/context.md` for source and viewport details; verify in code.
   Project sequencing, viewport policy, preparation and artifact delivery run
   through `application-tokens::build::build_project`. The CLI composes its
   dependencies and presents events; it does not coordinate these stages.
2. Preserve DTCG types, naming, deterministic ordering, resolver behavior,
   viewport ordering and the single viewport contract. Prefer domain-neutral models
   and do not hardcode a framework or output format into domain behavior.
3. Build ingestion uses `TokenLoader`: `FigmaTokenLoader` fetches, while
   `MaterializedTokenLoader` writes through an injected `DtcgWriter` and re-reads
   through the file/resolver path. Preserve this behavior, including source
   writes during dry-run. `TokenSource` only parses payloads. Do not route
   validation through a materializing loader: its selected-domain Figma path
   intentionally fetches without materializing.
   `domains.viewports` loads first; domain `ViewportContract` validates static
   `viewport.<name>` dimensions, lowercase names, distinct finite non-negative px
   widths and one `0px` base (ADR 0006). Thresholds determine order; unknown
   responsive names fail. No YAML axes, mode translations or fallback thresholds.
   Generation is a separate `TokenGenerator` pre-step before domain ingestion.
   Preserve successful contract reuse, repeated generation for a selected
   viewport domain, late format validation and sequential partial writes.
   Other token commands also have application use cases (ADR 0005).
   Preserve the distinct conversion registry and standalone-demo document shapes,
   validation preflight/aggregation order and explicit-path cleanup's sidecar policy.
   The standalone four-step demo is not configured project generation.
4. Renderer registration is not equivalent to selection: the build currently
   selects by bare format name, not `domain|format`. Test actual selection and
   output, not merely registration.
5. Add focused tests for the changed behavior and boundary failures. Reuse
   `packages/gecco-engine/crates/cli/tests/build_integration.rs` and
   `commands_integration.rs` and `output_parity.rs` where applicable;
   application `tests/build.rs` uses
   in-memory dependencies and `tests/architecture.rs` enforces declared edges.
   Run targeted crate tests, then broader
   workspace tests for cross-cutting changes.
6. Prefer offline tests. A live Figma build needs authorization and a valid
   `FIGMA_PAT` and overwrites tracked materialized tokens; inspect the worktree
   and protect existing changes before running it. Never log credentials.
   Update configuration schema and consumer docs for public changes.

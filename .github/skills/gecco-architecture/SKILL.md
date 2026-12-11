---
name: gecco-architecture
description: Analyze or change Gecco Rust architecture, application use cases, dependency boundaries, ports, adapters, or crate organization.
---

# Gecco architecture

Use this skill for architecture reviews and changes under `rust/apps/gecco-cli` and `rust/engines/`.

1. Trace the actual runtime path and Cargo dependencies before proposing a
   boundary. Read `.github/agent-context/context.md`, then the relevant code and tests.
   `application-tokens::build::build_project` owns build orchestration
   (ADR 0004), reusing preparation (ADR 0002) and `TokenLoader` (ADR 0003).
   `composition-tokens/src/build.rs` composes its plan; the build command only drives
   it and presents events. ADR 0005 extracts validate/generate/convert/clean;
   `composition-tokens/src/commands.rs` composes their driven dependencies.
   `ValidationSource` deliberately differs from materializing `TokenLoader`.
   `TokenSource` is a payload parser, not retrieval.
   ADR 0006 replaces optional breakpoint/axis fallbacks with one `viewports`
   contract; its invariants live in the token domain. Validation loads it through
   non-materializing `ValidationSource`, independently of build loaders.
   `application-components::compile_project` owns experimental component
   orchestration; component ports live there and token data crosses the
   bounded-context boundary through the versioned `token-catalog` contract
   (ADR 0007).
2. Separate **data flow** from **dependency direction**. An application-facing
   use-case interface is driving; a source, renderer or sink needed by the
   application is driven, irrespective of the current directory name.
3. Keep domain logic independent of infrastructure. Prefer application-owned
   contracts and inject adapters at the composition root. Domain crates already
   use general-purpose dependencies such as `serde` and `anyhow`; do not
   mistake “no infrastructure coupling” for “zero dependencies”. Source adapters
   may depend inward on application-owned ports, never the reverse.
4. Introduce a port or crate only for a real boundary. Preserve CLI and config
   compatibility, output order, DTCG materialization and errors unless an
   intentional change is specified. Component generation is experimental, not a
   production support guarantee; keep its application independent of token
   engine types and expose integration through the catalog contract.
5. Test domain logic in isolation and use focused integration/contract tests
   for wiring, failures and observable outputs. For crate changes, run
   `cargo test --manifest-path rust/Cargo.toml -p <crate-name>`;
   run `cargo test --manifest-path rust/Cargo.toml --workspace`
   for cross-cutting changes. Use existing formatting and lint checks.
   `rust/engines/design-token-engine/crates/application-tokens/tests/architecture.rs` checks actual Cargo
   normal/build declarations (including optional/target edges), the external
   inner-layer allow-list and thin token/component command reference guards.
   Preserve the specialized renderer reuse and dev-only contract-test
   distinctions. These guards do not replace reviewing direct standard-library
   I/O and runtime calls.
6. Update `.github/agent-context/context.md`, `.github/agent-context/codebase-summary.md` and affected
   developer docs when boundaries change. Add an ADR for consequential
   architectural decisions.

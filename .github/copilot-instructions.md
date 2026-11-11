# Agent guide

Artx is a Rust-first design-token compiler with TypeScript tooling and docs.
Treat the checked-out code and tests as the source of truth; distinguish
implemented behavior from architectural goals and prototypes.

## Before changing code

- Check `git status --short` and preserve existing changes, including generated
  Figma token files. Do not read, print, or commit credentials.
- Read [`agent-context/context.md`](agent-context/context.md) for the repo map and
  [`agent-context/active-task.md`](agent-context/active-task.md) for open work. Use
  [`agent-context/codebase-summary.md`](agent-context/codebase-summary.md) for deeper
  context; verify its claims against the implementation.
- Use the matching skill in [`skills/`](skills/) when relevant.
  [`agent-context/skills.md`](agent-context/skills.md) contains additional role principles.
- Inspect existing code and tests first. Make focused changes, preserve public
  behavior unless the task calls for a change, and surface errors explicitly.

## Architecture guardrails

- Keep business rules independent of filesystem, network, CLI and framework
  details. Prefer ports and injected implementations over concrete adapter
  calls in application logic.
- `artx-application-tokens::build::build_project` owns project sequencing,
  breakpoint/viewport policy, preparation and artifact delivery through ports
  (ADR 0004). `prepare_tokens` remains reusable (ADR 0002).
  `TokenLoader` is the driven retrieval contract (ADR 0003); configured
  file/Figma loaders, generation and output dependencies are composed in `Container`.
  Existing names do not prove dependency direction: `TokenSource` is currently
  in an `inbound` crate, but is a driven parser. Keep raw CLI configuration and
  direct filesystem/network/environment/terminal I/O out of application code.
  Validation, conversion, standalone generation and cleanup also use application
  entry points (ADR 0005). Keep validation's `ValidationSource` distinct from
  materializing build loads. Initialization is outer scaffolding, not a token use case.
- Run the application's `tests/architecture.rs` dependency-policy tests for
  crate changes. They check normal/build Cargo declarations and distinguish
  legitimate dev-only contract tests; Cargo compilation alone is not enforcement.
- The token pipeline works; component generation, Penpot, token publishing
  and agent-facing APIs are not complete. Do not present prototypes as
  production features.
- Preserve DTCG compatibility, deterministic output, viewport/alias semantics,
  configuration compatibility and explicit errors. Update schemas, docs and
  dependent call sites when a public contract changes.

## Validation and handoff

- Run the smallest relevant tests, lint and build; report failures and checks
  not run. See `agent-context/context.md` and the relevant skill for commands.
- `examples/storybook-figma` uses the live API and materializes tracked token
  files. Do not run live builds without authorization, a valid `FIGMA_PAT`,
  and an explicit plan for preserving any existing changes.
- Keep `.github/agent-context/` and directly related developer/consumer docs
  accurate when architecture or user-facing behavior changes. Do not claim
  validation that has not been performed.

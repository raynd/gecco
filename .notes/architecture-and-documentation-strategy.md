# Architecture & Documentation Strategy

> **Status (2026-09-01):** the core recommendation of this memo — split
> consumer vs. engineering documentation, keep rustdoc for the Rust API, use
> diagrams-as-code — is **implemented**. `nodejs/apps/docs-consumer/` (Starlight) and
> `nodejs/apps/docs-developer/` (Starlight: architecture, ADRs, contributing, rustdoc
> under `/rustdoc/`) exist and are split by audience per
> [ADR 0001](../nodejs/apps/docs-developer/src/content/docs/decisions/0001-two-documentation-apps.mdx).
> Mermaid is in use inline (`nodejs/apps/docs-developer/.../architecture/overview.mdx`).
> **Not yet done:** a dedicated Structurizr/PlantUML architecture model — see
> §6 below for what that would add.

## 1. Why

GECCO is evolving from a design-token transformation utility into a broader
**design-system compiler and developer tooling platform**. The architecture
already supports this direction; the documentation strategy's job is to make
that architecture explicit, versionable, and increasingly AI-readable — not
to introduce unnecessary restructuring.

Central shape of the system:

```text
Design Sources → Parse/Normalize → Design System Model (IR)
              → Resolve/Validate/Transform → Compile/Render
              → Frontend / Documentation / Agent Outputs
```

The repository's `adapters/{tokens,render}/*` layout already mirrors this:
source adapters feed a domain/IR, renderers turn the IR into CSS/SCSS/JS/DTCG/
Storybook/manifest outputs, and sinks persist them. CSS, React, DTCG, and
Storybook are all *outputs* of the same domain model — the domain itself
should never know about the final rendering technology.

## 2. Three documentation layers

Each layer answers a different question and has a different reader:

| Layer | Question | Implementation |
| --- | --- | --- |
| Consumer docs | "How do I use GECCO?" | `nodejs/apps/docs-consumer/` (Starlight) |
| Rust API docs | "What does this type/function/module do?" | `cargo doc`, symlinked into `nodejs/apps/docs-developer/rustdoc/` |
| Engineering docs | "How does the system work, and why was it designed this way?" | `nodejs/apps/docs-developer/` (architecture, concepts, ADRs, diagrams, contributing) |

Starlight (consumer) should stay focused on getting-started, CLI/config
reference, token sources/presets, output targets, and troubleshooting — it
should not become an internal architecture wiki. Rustdoc should explain API
*behavior*, not the whole system's architecture; write meaningful doc-comments
on public and architecturally significant types (see example in
`nodejs/apps/docs-developer/.../contributing/rust-guide.mdx`). mdBook was considered and
rejected — Starlight already covers long-form docs, so a second Rust-native
doc tool would be redundant.

## 3. Architecture documentation levels

Document architecture at multiple zoom levels, mapping cleanly onto the repo:

1. **System context** — designer/developer → GECCO → frontend projects/design
   systems.
2. **Containers** — CLI, domain, ports, adapters.
3. **Domain** — tokens (Token/Collection/Mode/Alias/Value), components
   (Component/Variant/State/Property).
4. **Modules** — maps directly to Rust crates (`nodejs/apps/docs-developer/.../architecture/crates.mdx`).

## 4. Diagrams as code

Prefer text-based diagram sources committed to Git (`.dsl`, `.puml`, `.mmd`)
over static images — they diff meaningfully, review well, and stay
AI-readable. Division of tools by job:

| Need | Tool |
| --- | --- |
| Simple flow / inline docs diagram | Mermaid *(in use today)* |
| Overall architecture / C4 model | Structurizr *(proposed, not started)* |
| Detailed UML (class/sequence/state) | PlantUML *(proposed, not started)* |

Don't introduce every tool at once. Structurizr is worth adopting once the
architecture is large enough to justify a formal model stored as
`docs/engineering/architecture/workspace.dsl`; PlantUML is worth adding when a
concrete diagram needs real UML semantics. Structurizr can also export to
PlantUML/Mermaid, so it doesn't compete with the others.

## 5. Architecture Decision Records

Significant decisions live as ADRs in
`nodejs/apps/docs-developer/src/content/docs/decisions/` (numbered,
`000N-title.mdx`, Status/Context/Decision/Consequences). ADR 0001 (two
documentation apps) is the first. ADRs matter especially for AI-assisted
development: they capture *why*, not just *what exists* — a plain
`git log` or source read can't recover that.

Candidate future ADRs (not yet written): domain model shape, adapter-based
rendering, token alias resolution, error-handling conventions, configuration
model, plugin strategy, agent-readable design model.

## 6. AI-friendly architecture

The repository should let an AI coding agent answer, from the repo alone:
what GECCO is, where the domain model and ports/adapters live, how tokens
enter the system (file/preset/scale/Figma), how aliases resolve, how to add a
new renderer, what architectural constraints exist, and why the architecture
looks the way it does. The goal isn't more documentation — it's making the
architecture *explicit*. In practice this means: keep `.github/agent-context/` accurate and
short, write ADRs for real decisions, and keep source code, design model,
architecture model, and ADRs mutually consistent rather than treating
"documentation" as a separate deliverable from the code.

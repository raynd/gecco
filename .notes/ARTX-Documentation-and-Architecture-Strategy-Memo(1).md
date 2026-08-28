# ARTX — Documentation & Architecture Strategy Memo

## 1. Purpose

ARTX is evolving from a design-token transformation utility into a broader **design-system compiler and developer tooling platform**.

The current architecture is already a strong foundation for this direction. The documentation strategy should therefore not introduce unnecessary restructuring, but make the existing architecture explicit, understandable, versionable, and increasingly AI-readable.

The central idea is:

```text
Design Sources
      ↓
Parse / Normalize
      ↓
Design System Model / IR
      ↓
Resolve / Validate / Transform
      ↓
Compile / Render
      ↓
Frontend / Documentation / Agent Outputs
```

---

## 2. Current Repository Architecture

The current Rust package structure already resembles a hexagonal / clean architecture:

```text
packages/
└── artx-cli/
    ├── bin/
    ├── crates/
    │   ├── adapters/
    │   │   ├── inbound/
    │   │   └── outbound/
    │   ├── cli/
    │   ├── domain/
    │   │   ├── components/
    │   │   └── tokens/
    │   └── ports/
    │       ├── inbound/
    │       └── outbound/
    ├── scripts/
    ├── Cargo.toml
    └── package.json
```

This separation should remain the architectural foundation.

Conceptually:

```text
             ┌─────────────────┐
             │      CLI        │
             │    Inbound      │
             └────────┬────────┘
                      │
                      ▼
             ┌─────────────────┐
             │      Ports      │
             │    Inbound      │
             └────────┬────────┘
                      │
                      ▼
             ┌─────────────────┐
             │     Domain      │
             │                 │
             │ Tokens          │
             │ Components      │
             │ Design Model    │
             └────────┬────────┘
                      │
                      ▼
             ┌─────────────────┐
             │      Ports      │
             │    Outbound     │
             └────────┬────────┘
                      │
                      ▼
             ┌─────────────────┐
             │    Adapters     │
             │    Outbound     │
             └─────────────────┘
```

---

## 3. ARTX Is Already Becoming a Compiler

The current build artifacts indicate that ARTX is already structured around multiple input and output adapters.

Input-side concepts include:

```text
Figma
File
Preset
Scale
```

Output-side concepts include:

```text
CSS
SCSS
JavaScript
React
JSON
DTCG
Handlebars
Storybook
Manifest
```

This suggests that ARTX should be documented as a **compiler pipeline**, not merely as:

```text
Figma → CSS
```

A better conceptual model is:

```text
                    INPUTS
                       │
        ┌──────────────┼──────────────┐
        ▼              ▼              ▼
      Figma           File          Preset
        │              │              │
        └──────────────┼──────────────┘
                       ▼
                     PARSE
                       │
                       ▼
                  NORMALIZE
                       │
                       ▼
             DESIGN SYSTEM MODEL
                       │
              ┌────────┼────────┐
              ▼        ▼        ▼
           Resolve  Validate  Transform
              │        │        │
              └────────┼────────┘
                       ▼
                    COMPILE
                       │
        ┌──────────────┼──────────────┐
        ▼              ▼              ▼
       CSS            React           JSON
       SCSS           JS              DTCG
       HBS            Storybook       Manifest
```

This model should become one of the central architectural concepts in the documentation.

---

## 4. The Design Model / Intermediate Representation

One of the most important long-term architectural concepts should be a framework-independent **Design System Model**, effectively an intermediate representation (IR).

The domain model should represent design-system concepts without being coupled to CSS, React, SCSS, or another frontend framework.

Conceptually:

```text
Figma
JSON
Preset
Scale
  │
  ▼
┌────────────────────────┐
│ Design System Model /  │
│ Intermediate           │
│ Representation (IR)    │
└────────────┬───────────┘
             │
       ┌─────┼─────┐
       ▼     ▼     ▼
      CSS   React  DTCG
       │     │      │
      SCSS   JS    JSON
       │     │      │
       └─────┼──────┘
             ▼
         Storybook
         Manifest
         Future Outputs
```

This creates a strong architectural boundary.

CSS is an output.

React is an output.

DTCG is an output.

Storybook is an output.

Potential future AI/agent schemas can also be outputs.

The domain should not need to know about the final rendering technology.

---

## 5. Existing Adapter Architecture

The existing structure strongly supports this compiler model.

Conceptually:

```text
adapters/
│
├── tokens/
│   ├── figma
│   ├── file
│   ├── preset
│   └── scale
│
├── render/
│   ├── css
│   ├── scss
│   ├── js
│   ├── react
│   ├── json
│   ├── dtcg
│   ├── hbs
│   ├── storybook
│   └── manifest
│
└── sink/
    └── fs
```

The conceptual architecture is therefore:

```text
Source Adapters
      ↓
   Domain / IR
      ↓
   Renderers
      ↓
    Sinks
```

This is a useful abstraction to document explicitly.

---

## 6. Documentation Strategy

The project should distinguish three documentation layers.

```text
Documentation
│
├── Consumer Documentation
│   └── Astro Starlight
│
├── Code / API Documentation
│   └── Rustdoc
│
└── Engineering Documentation
    ├── Architecture
    ├── Concepts
    ├── ADRs
    ├── Diagrams
    └── Development
```

Each layer answers a different question.

### Consumer Documentation

> How do I use ARTX?

### Rust API Documentation

> What does this type/function/module do?

### Engineering Documentation

> How does the system work and why was it designed this way?

---

## 7. Astro Starlight

The existing Astro Starlight documentation should remain the primary consumer-facing documentation.

It should focus on:

```text
Getting Started
Installation
CLI
Configuration
Commands
Token Sources
Token Presets
Typography
Outputs
CSS
SCSS
React
JavaScript
DTCG
Storybook
Examples
Recipes
Troubleshooting
Migration Guides
Reference
```

Starlight should not become a large internal architecture wiki.

The main question for Starlight is:

> How can a developer successfully use ARTX?

---

## 8. Rustdoc

Rustdoc should document the actual Rust API.

Basic commands:

```bash
cargo doc
```

For local development:

```bash
cargo doc --open
```

For internal/private API documentation where useful:

```bash
cargo doc --document-private-items
```

Important public and architectural types should have meaningful documentation.

Example:

```rust
/// Resolves a token reference against the current design model.
///
/// Alias resolution may traverse multiple levels.
///
/// # Errors
///
/// Returns an error when a referenced token does not exist
/// or when an alias cycle is detected.
pub fn resolve(
    token: &Token,
    model: &DesignModel,
) -> Result<ResolvedToken, ResolveError>
```

Rustdoc should explain API behavior.

It should not be expected to explain the complete system architecture.

---

## 9. docs.rs

If ARTX is eventually distributed as public Rust crates, docs.rs can provide generated Rust API documentation based on rustdoc.

For internal/company tooling this may not be necessary.

The architecture should nevertheless remain compatible with standard Rust documentation conventions.

---

## 10. mdBook

mdBook is another Rust-oriented technical documentation system.

It is useful for:

- technical books
- developer handbooks
- long-form internal documentation
- structured Markdown documentation

However, because ARTX already has Astro Starlight, mdBook should not be introduced merely because it is Rust-native.

Use Starlight for consumer documentation unless there is a concrete reason to create a separate technical book.

---

## 11. Engineering Documentation

Engineering documentation should live separately from the consumer docs.

A possible structure:

```text
docs/
├── site/
│   └── Astro Starlight
│
└── engineering/
    ├── architecture/
    ├── concepts/
    ├── decisions/
    ├── development/
    └── diagrams/
```

The exact placement should be adapted to the existing repository structure.

---

## 12. Architecture Documentation Levels

Architecture should be documented at several levels.

### Level 1 — System Context

```text
Designer / Developer
        │
        ▼
      ARTX
        │
        ▼
Frontend Projects / Design Systems
```

### Level 2 — Containers

```text
ARTX
│
├── CLI
├── Domain
├── Ports
└── Adapters
```

### Level 3 — Domain

```text
Domain
│
├── Tokens
│   ├── Token
│   ├── Collection
│   ├── Mode
│   ├── Alias
│   └── Value
│
└── Components
    ├── Component
    ├── Variant
    ├── State
    └── Property
```

### Level 4 — Components / Modules

Detailed module-level architecture can then map directly to Rust crates and modules.

---

## 13. Diagram as Code

Architecture diagrams should preferably be represented as text and committed to Git.

Avoid relying on:

```text
architecture.png
architecture.jpg
screenshots
```

as the source of truth.

Prefer:

```text
workspace.dsl
architecture.puml
architecture.mmd
```

Benefits:

- Git versioning
- meaningful diffs
- code review
- reproducibility
- CI generation
- AI readability
- easier maintenance

The diagram becomes part of the architecture rather than a static illustration.

---

## 14. Structurizr

Structurizr is a strong candidate for the overall ARTX architecture model.

It is based around the C4 model and uses a text-based architecture model.

Potential views:

```text
System Context
Container
Component
Dynamic
Deployment
```

A central architecture model could be stored as:

```text
docs/engineering/architecture/workspace.dsl
```

The important architectural principle is:

```text
Architecture Model
        ↓
Architecture Views
        ↓
Rendered Diagrams
```

This is preferable to independently maintaining many disconnected diagrams.

Structurizr can also export architecture representations to formats such as PlantUML and Mermaid.

---

## 15. PlantUML

PlantUML is useful for detailed UML.

Particularly:

```text
Class Diagrams
Sequence Diagrams
Component Diagrams
State Diagrams
Activity Diagrams
Deployment Diagrams
```

Example:

```plantuml
@startuml

FigmaAdapter --> TokenParser
TokenParser --> DesignModel
DesignModel --> TokenResolver
TokenResolver --> Compiler
Compiler --> CssRenderer

@enduml
```

Use PlantUML when detailed interaction or UML semantics are important.

---

## 16. Mermaid

Mermaid is ideal for lightweight diagrams embedded directly into Markdown.

Example:

```mermaid
flowchart LR
    Input --> Parse
    Parse --> Normalize
    Normalize --> Resolve
    Resolve --> Validate
    Validate --> Compile
    Compile --> Render
```

Use Mermaid for:

- simple flows
- sequences
- state diagrams
- lightweight architecture diagrams
- diagrams embedded directly into documentation

Mermaid is especially convenient inside Astro Starlight and GitHub-oriented Markdown.

---

## 17. Recommended Division of Diagram Tools

The tools should not be treated as competitors.

Use the smallest tool that expresses the required information.

```text
Simple flow
    → Mermaid

Inline documentation diagram
    → Mermaid

Overall architecture
    → Structurizr

C4 model
    → Structurizr

Detailed UML
    → PlantUML

Class relationships
    → PlantUML

Sequence / state behavior
    → PlantUML
```

D2 can be evaluated later if there is a specific need for its diagramming and layout capabilities.

---

## 18. Recommended Architecture Stack

A sensible initial stack is:

| Area | Tool |
|---|---|
| Consumer Documentation | Astro Starlight |
| Rust API | rustdoc / cargo doc |
| Architecture Model | Structurizr DSL |
| C4 Architecture | Structurizr |
| Detailed UML | PlantUML |
| Inline Diagrams | Mermaid |
| Architecture Decisions | ADR Markdown |
| Versioning | Git |
| AI Context | Markdown + DSL + Source |

Do not introduce every tool immediately.

A pragmatic starting point is:

```text
Astro Starlight
+
rustdoc
+
Mermaid
+
ADRs
```

Structurizr can be introduced once the architecture is large enough to justify a formal architecture model.

PlantUML should be added when detailed UML diagrams provide actual value.

---

## 19. Architecture Decision Records

Important architectural decisions should be documented as ADRs.

Possible structure:

```text
docs/engineering/decisions/

0001-hexagonal-architecture.md
0002-rust-workspace-structure.md
0003-domain-model.md
0004-design-model-as-ir.md
0005-adapter-based-rendering.md
0006-token-alias-resolution.md
0007-error-handling.md
0008-configuration-model.md
0009-plugin-strategy.md
0010-agent-readable-design-model.md
```

Example:

```markdown
# ADR-0004: Design Model as Intermediate Representation

## Status

Accepted

## Context

ARTX generates multiple frontend and design-system outputs.

## Decision

Use a framework-independent design model as an intermediate representation.

## Consequences

Positive:

- Multiple output formats
- Framework independence
- Easier validation
- Easier testing
- Future AI/agent outputs

Negative:

- Additional abstraction layer
- More domain modeling
```

ADRs are particularly valuable for AI-assisted development because they document not only what exists, but why.

---

## 20. AI-Friendly Architecture

The repository should increasingly become understandable to AI coding agents.

An agent should be able to answer:

```text
What is ARTX?

What is the domain model?

Where are tokens defined?

Where do Figma tokens enter the system?

How are aliases resolved?

Where are renderers implemented?

How do I implement a new renderer?

What architectural constraints exist?

Why was this architecture chosen?
```

The goal is not to make documentation verbose.

The goal is to make the architecture explicit.

---

## 21. Documentation as Context Engineering

Documentation can be viewed as structured context for both humans and AI agents.

```text
                 AI Agent
                    │
        ┌───────────┼───────────┐
        ▼           ▼           ▼
      Source      ADRs       Architecture
        │           │           │
        ▼           ▼           ▼
      Code       Decisions     Model
        │           │           │
        └───────────┼───────────┘
                    ▼
             System Understanding
```

A repository containing source code, architecture models, ADRs, and design-model documentation provides significantly more context than source code alone.

---

## 22. Documentation as a Machine-Readable Engineering Model

The long-term target should not be:

> "Have lots of documentation."

The target should be:

> "Maintain a machine-readable engineering model of ARTX."

The repository should contain:

```text
Source Code
     +
Design Model
     +
Architecture Model
     +
ADRs
     +
API Documentation
     +
Consumer Documentation
```

Together these describe:

```text
WHAT
    the system is

HOW
    it works

WHY
    it is designed this way

HOW TO USE
    the system

WHERE
    to extend it

WHAT IT CAN BECOME
    as the architecture evolves
```

---

## 23. Potential Future CI Documentation Pipeline

Documentation can eventually become part of CI.

Possible pipeline:

```text
Code Change
    ↓
cargo check
    ↓
cargo test
    ↓
cargo doc
    ↓
Architecture validation
    ↓
Generate diagrams
    ↓
Build Starlight
    ↓
Deploy documentation
```

A future AI-assisted workflow could additionally be:

```text
Pull Request
    ↓
AI analyzes changed modules
    ↓
Detect architectural impact
    ↓
Suggest architecture / ADR changes
    ↓
Generate diagram diff
    ↓
Human review
```

AI should propose changes, not silently become the authority over architecture.

---

## 24. Proposed Documentation Structure

A possible target structure:

```text
repository/
│
├── packages/
│   └── artx-cli/
│       ├── crates/
│       ├── Cargo.toml
│       └── README.md
│
├── docs/
│   │
│   ├── site/
│   │   └── Astro Starlight
│   │
│   └── engineering/
│       │
│       ├── architecture/
│       │   ├── workspace.dsl
│       │   ├── system-context.md
│       │   ├── containers.md
│       │   ├── domain.md
│       │   └── compiler-pipeline.md
│       │
│       ├── decisions/
│       │   ├── 0001-*.md
│       │   ├── 0002-*.md
│       │   └── ...
│       │
│       ├── concepts/
│       │   ├── design-model.md
│       │   ├── token-resolution.md
│       │   ├── semantic-tokens.md
│       │   ├── components.md
│       │   └── compiler.md
│       │
│       ├── development/
│       │   ├── contributing.md
│       │   ├── testing.md
│       │   └── release.md
│       │
│       └── diagrams/
│           ├── mermaid/
│           ├── plantuml/
│           └── generated/
│
└── target/
    └── doc/
        └── rustdoc
```

This is a target architecture, not a recommendation to reorganize everything immediately.

---

## 25. Existing `target/` Directory

The `target/` tree should be ignored when analyzing the source architecture.

It contains generated Rust build artifacts such as:

```text
.rlib
.d
debug/
release/
incremental/
```

These do not belong to the conceptual architecture.

However, the generated library names are useful evidence of the existing module boundaries.

They indicate that the architecture already contains separate concepts such as:

```text
artx_domain_tokens
artx_domain_components

artx_port_inbound
artx_port_outbound

artx_adapter_tokens_figma
artx_adapter_tokens_file
artx_adapter_tokens_preset
artx_adapter_tokens_scale

artx_adapter_render_css
artx_adapter_render_scss
artx_adapter_render_js
artx_adapter_render_react
artx_adapter_render_json
artx_adapter_render_dtcg
artx_adapter_render_hbs
artx_adapter_render_storybook
artx_adapter_render_manifest

artx_adapter_sink_fs
```

This strongly reinforces the compiler / ports-and-adapters model.

---

## 26. Architectural Principle: One Source of Truth

The same architectural information should not be manually duplicated across many formats.

Avoid:

```text
architecture.png
architecture.md
architecture.puml
architecture.mmd
```

where every file is independently maintained.

Prefer:

```text
Architecture Model
       │
       ├── Structurizr
       ├── PlantUML
       └── Mermaid
```

Likewise, the Design Model should be the source of truth for generated outputs:

```text
Design Model
       │
       ├── CSS
       ├── SCSS
       ├── JS
       ├── TypeScript
       ├── React
       ├── JSON
       ├── DTCG
       ├── Storybook
       └── Manifest
```

---

## 27. Long-Term Architecture

The long-term ARTX architecture can be understood as:

```text
                         ARTX
                          │
                 Design System Compiler
                          │
            ┌─────────────┴─────────────┐
            │                           │
         Sources                      Model
            │                           │
      ┌─────┼─────┐             Design System IR
      ▼     ▼     ▼                    │
    Figma  JSON  Preset                │
                                       │
                         ┌─────────────┼─────────────┐
                         ▼             ▼             ▼
                      Tokens       Components     Semantics
                         │             │             │
                         └─────────────┼─────────────┘
                                       ▼
                                    Compilers
                                       │
                 ┌─────────────────────┼──────────────────┐
                 ▼                     ▼                  ▼
                CSS                  React               JSON
                 │                     │                  │
                 ▼                     ▼                  ▼
             Frontend UI         Component Library    Agents
```

The architecture should allow this evolution without requiring all future capabilities to exist today.

---

## 28. Long-Term AI / Agent Direction

The same architecture can eventually support AI-oriented outputs.

Conceptually:

```text
Design System IR
       │
       ├── CSS
       ├── React
       ├── Storybook
       ├── Documentation
       ├── Component Manifest
       └── Agent-readable schema
```

This becomes especially interesting in the context of an AI-native frontend ecosystem.

If browsers and frontend runtimes increasingly expose AI/agent capabilities, the value of a clean, semantic, machine-readable design-system model increases.

Instead of giving an AI agent arbitrary CSS and screenshots, ARTX could eventually expose structured concepts such as:

```text
Component
Variant
State
Token
Semantic Role
Spacing
Typography
Color
Interaction
Accessibility
Layout Constraint
```

That is a much richer foundation for AI-generated or AI-adapted frontend experiences.

---

## 29. Strategic Positioning

ARTX should therefore not be positioned internally merely as:

> Figma-to-CSS tooling.

A stronger long-term description is:

> **ARTX is a design-system compiler and developer platform that transforms design-system source data into a normalized semantic model and multiple frontend, documentation, and eventually agent-oriented outputs.**

This positioning aligns well with the current Rust architecture.

The important architectural asset is the model between source and output:

```text
Design Source
      ↓
Normalized Design Model / IR
      ↓
Multiple Outputs
```

That intermediate model is potentially more valuable than any individual renderer.

---

## 30. Recommended Immediate Actions

### Action 1 — Keep the current Rust architecture

Do not restructure `domain`, `ports`, and `adapters` purely for documentation.

### Action 2 — Make the Design Model explicit

Document which concepts belong to the domain and which belong to adapters.

### Action 3 — Establish ADRs

Start documenting major architectural decisions before the system becomes difficult to reason about.

### Action 4 — Add one architecture overview

Start with:

```text
Source → Domain / IR → Renderer → Sink
```

Then expand when necessary.

### Action 5 — Establish Rustdoc conventions

Important public and architectural types should have useful rustdoc.

### Action 6 — Keep Starlight consumer-focused

Do not turn consumer documentation into an internal architecture wiki.

### Action 7 — Make the repository AI-readable

Prefer structured information:

```text
Markdown
YAML
JSON
Rust
DSL
```

over information that exists only inside screenshots or graphical design tools.

---

## 31. Recommended Tooling Matrix

| Requirement | Recommended Tool |
|---|---|
| Consumer docs | Astro Starlight |
| Rust API docs | rustdoc / cargo doc |
| Rust API hosting | docs.rs, if public |
| Long-form technical book | mdBook, optional |
| Architecture model | Structurizr DSL |
| C4 architecture | Structurizr |
| Detailed UML | PlantUML |
| Inline diagrams | Mermaid |
| Alternative diagrams | D2, optional |
| Architecture decisions | ADR Markdown |
| Versioning | Git |
| AI context | Source + Markdown + DSL + ADRs |
| CI documentation | cargo doc + Starlight + diagram generation |

---

## 32. Final Architectural Principle

The documentation architecture should mirror the software architecture.

```text
                 ARTX REPOSITORY
                       │
        ┌──────────────┼───────────────┐
        ▼              ▼               ▼
      Source         Design         Architecture
       Code           Model             Model
        │              │                 │
        ▼              ▼                 ▼
     rustdoc         Outputs             DSL
        │              │                 │
        └──────────────┼─────────────────┘
                       ▼
                  Documentation
                       │
             ┌─────────┴─────────┐
             ▼                   ▼
          Humans              AI Agents
```

The ultimate goal is a repository where architecture, source code, design-system semantics, decisions, and documentation reinforce each other.

ARTX then becomes not just a tool that generates frontend code, but a **structured design-system engineering platform**.

---

## 33. Next Repository Analysis

The next useful step is to inspect the actual Rust source tree in more detail.

Useful commands:

```bash
tree -L 5 packages/artx-cli/crates
```

and:

```bash
find packages/artx-cli/crates -name '*.rs' | sort
```

This can be used to reconstruct the actual module graph and compare it with the intended architecture.

The resulting analysis can then produce:

```text
Current Architecture
        ↓
Actual Module Graph
        ↓
Architecture Gaps
        ↓
Documentation Gaps
        ↓
Structurizr Model
        ↓
ADR Roadmap
        ↓
Rustdoc Strategy
        ↓
Starlight Information Architecture
```

The important principle is to evolve the documentation architecture from the real codebase rather than imposing a generic architecture template.

# Phase 1: Architecture Audit

> This document is the deliverable for **Phase 1 — Repository and Architecture Discovery**
> as defined in `gecco-components-prompt.md` §15. It reports what already exists,
> what was missing, and the proposed implementation plan **at that time**.
> For the current implementation see the [repository map](../../../docs/architecture/repository-structure.md).

---

## 1. What Already Exists

### 1.1 Component Domain (`crates/domain/components/`)

A single-file crate with:
- `ComponentSpec` — root container (Vec<Component> + metadata HashMap)
- `Component` — name, description, props (HashMap), states (Vec), slots (Vec), default_state
- `Property` — type (enum: String/Number/Boolean/TokenReference), default_value, description, required
- `State` — name, description, overrides (HashMap<String,String>)
- `Slot` — name, description, required
- `processor::validate_spec()` — checks non-empty spec, non-empty name, default state exists
- 3 unit tests (creation, validation, state overrides)

**Assessment:** Minimal scaffold. No versioning, no accessibility, no interaction contracts,
no structured token bindings, no composition constraints, no target capability model.

### 1.2 Component Ports

**Inbound (`crates/ports/inbound/src/lib.rs`):**
- `ComponentSpecSource` trait — `parse_spec(&self, input: &str) -> Result<()>` (returns unit, not a spec!)
- `name(&self) -> &'static str`

**Outbound (`crates/ports/outbound/src/lib.rs`):**
- `ComponentRenderer` trait — `render_component(&self, spec: &ComponentSpec) -> Result<String>`
- `extension()`, `output_subdir()`

**Assessment:** The inbound port's signature is broken — it returns `Result<()>` instead of
a parsed spec. The outbound port takes the domain type directly (acceptable for hexagonal).

### 1.3 Component Adapters

| Adapter | Status |
|---------|--------|
| `components-json` (inbound) | Stub — has `RawComponentSpec`/`RawComponent`/`RawProperty` structs but `parse_spec()` returns `Ok(())` without parsing |
| `render-react` (outbound) | Stub — has config struct, `render_component()` returns empty string |
| `render-hbs` (outbound) | Stub — has config struct, `render_component()` returns empty string |

### 1.4 CLI Component Command

`crates/cli/src/commands/component.rs`:
- Reads input file from disk (direct `std::fs` — violates hexagonal boundary)
- Calls a local stub parser (`parse_component_spec`) that returns an empty `ComponentSpec`
- Prints component count and names
- Does NOT invoke any renderer or produce output artifacts

### 1.5 Token Pipeline (Authoritative — Must Not Duplicate)

Fully working end-to-end:
- `domain-tokens` — DTCG model, resolution, math, handlers, viewport contract
- `application-tokens` — build orchestration (ADR 0002–0005), `TokenLoader`, `prepare_tokens`
- Inbound adapters: `tokens-file`, `tokens-preset`, `tokens-scale`, `tokens-figma`
- Outbound adapters: `render-css`, `-scss`, `-js`, `-json`, per-domain renderers, `render-manifest`, `render-storybook`, `render-dtcg`, `sink-fs`
- CSS output uses custom properties with a prefix/subject naming scheme

### 1.6 Existing Documentation

- `.github/agent-context/components/README.md` — initiative overview (we wrote this)
- `.github/agent-context/components/ARCHITECTURE.md` — five-layer architecture (we wrote this)
- `.github/agent-context/components/SPECIFICATION.md` — specification design (we wrote this)
- `.github/agent-context/components/TOKEN_SYSTEM.md` — token architecture (we wrote this)
- `.github/skills/gecco-ui-architecture/SKILL.md` — three-layer model (Functionality/Markup/Styling)
- `.github/skills/gecco-architecture/SKILL.md` — general architecture principles

### 1.7 Existing React Implementation

There is **no existing React component implementation** in the repository.
The `render-react` adapter is a stub returning an empty string.
The `research-discovery/components-sandbox/` contains a hand-authored Button (Vite + TS)
with token-driven CSS, but this is prior art / prototype, not generated output.

### 1.8 Existing IR

**No intermediate representation exists.** The `ComponentRenderer` port takes the raw
domain `ComponentSpec` directly. There is no normalization, validation pipeline, or IR stage.

### 1.9 AI-Agent Interoperability

**Nothing exists.** No catalog, no capability metadata, no protocol adapters.

### 1.10 Protocol Integration (A2UI, AG-UI, WebMCP)

**Nothing exists.** No references to any of these protocols in the codebase.

---

## 2. Architectural Gaps (What's Missing)

| Gap | Severity | Notes |
|-----|----------|-------|
| No versioning in component model | High | Kernel prompt requires schema + component version |
| No accessibility contracts | High | Must be machine-readable and enforceable |
| No interaction/behavior model | High | States exist but no transitions, events, or actions |
| No structured token binding | High | `TokenReference(String)` is unstructured; no CSS property mapping |
| No template/structure model | High | Only flat slots; no element hierarchy, no semantic roles |
| No composition constraints | Medium | No allowed-children rules, no variant definitions |
| No target capability model | Medium | No supported-targets or fallback declarations |
| No AI-agent metadata | Medium | Required for Phase 4 but must be in the spec schema |
| Broken `ComponentSpecSource` port | High | Returns `Result<()>` instead of a parsed spec |
| No IR / normalization stage | Medium | Needed for multi-target consistency |
| No validation pipeline (9 levels) | High | Only basic structural checks exist |
| No CSS generation for components | High | Token pipeline exists but no component→CSS path |
| No Handlebars implementation | Medium | Stub only; needed for Phase 3 |
| No React implementation | High | Stub only; primary target for Phase 3 |
| No protocol adapters | Low (Phase 4) | A2UI/AG-UI/WebMCP — later phase |
| CLI reads files directly in component cmd | Medium | Violates hexagonal boundary (should use a port) |

---

## 3. Duplicated or Overlapping Abstractions

| Item | Assessment |
|------|------------|
| `packages/gecco-spec/` (our new scaffold) | **Duplicates** the existing `crates/domain/components/`. Should be removed or repurposed. |
| `packages/gecco-tokens/` (our new scaffold) | **Duplicates** the existing `crates/domain/tokens/`. Must be removed. |
| `packages/gecco-engine/` (our new scaffold) | **Duplicates** the existing `crates/application/tokens/` + compiler stages. Should be removed or repurposed as the component application layer. |
| `packages/gecco-adapter-react/` (our new scaffold) | **Duplicates** the existing `crates/adapters/outbound/render-react/`. Should be removed. |
| Our five-layer docs vs. skill's three-layer model | The kernel prompt defines 5 layers; the existing skill defines 3 (Functionality/Markup/Styling). These need reconciliation. |

**Recommendation:** Remove the four new `packages/gecco-*` scaffolds we created.
All component work should extend the existing Rust workspace at `packages/gecco-engine/crates/`.

---

## 4. The Five-Layer Model vs. Existing Architecture

The kernel prompt defines five **conceptual** layers (§3.1: "These are conceptual
responsibility boundaries, not necessarily five separate packages, crates, or runtime systems").

Mapping to existing Rust workspace:

| Kernel Layer | Existing Home | Gap |
|---|---|---|
| L1: Headless Interaction | `domain-components` (states exist; no transitions/events/actions) | Extend domain model |
| L2: Universal Templates | `domain-components` (slots exist; no element hierarchy) | Extend domain model |
| L3: Token-to-CSS Binding | `domain-tokens` + renderers (token pipeline works; no component→CSS path) | New application use case + adapter |
| L4: Scoped Compositions | `domain-components` (no variant/composition model) | Extend domain model |
| L5: Domain Assembly | Not applicable to the compiler (consumer-side concern) | Document only; not a compiler responsibility |

**Key insight:** Layers 1, 2, and 4 are all part of the **component domain model** (what
the specification describes). Layer 3 is a **cross-domain concern** (component references
tokens; the token domain resolves them). Layer 5 is a **consumer concern** (applications
compose components; the compiler doesn't own this).

The existing `domain-components` crate is the right home for L1+L2+L4.
The token pipeline already handles L3's resolution side.
We need a new **application use case** that orchestrates: spec → validate → resolve tokens → IR → render.

---

## 5. Recommended Minimal Changes (Phase 2 Scope)

### 5.1 Remove Our Parallel Scaffolds
Delete `packages/gecco-spec/`, `packages/gecco-tokens/`, `packages/gecco-engine/`,
`packages/gecco-adapter-react/`. All work extends the existing Rust workspace.

### 5.2 Extend `domain-components`
Evolve the existing model to cover L1+L2+L4:
- Add versioning (schema_version, component_version)
- Add structured interaction model (states with transitions, events, actions)
- Add accessibility contracts (ARIA requirements, focus rules, keyboard behavior)
- Add template/structure model (element hierarchy with semantic roles)
- Add composition constraints (allowed children, variant definitions)
- Add token binding structure (property → CSS property → token path)
- Add target capability declarations

### 5.3 Fix `ComponentSpecSource` Port
Change signature from `Result<()>` to `Result<ComponentSpec>`.

### 5.4 Implement `components-json` Adapter
Actually parse JSON into the domain model (currently a no-op stub).

### 5.5 Add Component Application Use Case
New module in `crates/application/` (or extend existing) for:
- LoadComponent → ValidateComponent → ResolveTokens → NormalizeToIR → CompileComponent

### 5.6 Implement `render-react` and `render-hbs`
Generate actual TSX / Handlebars from the validated spec + resolved tokens.

### 5.7 Add Component CSS Generation
New outbound adapter (or extend existing renderers) that produces scoped, layered CSS
from the component's token bindings.

### 5.8 Add Validation Pipeline
Multi-level validation: schema → type → semantic → token-ref → composition → a11y → target.

---

## 6. Unresolved Questions

| # | Question | Resolution Needed In |
|---|----------|---------------------|
| 1 | Should the five layers be separate Rust types within `domain-components`, or one unified spec type with sub-structs? | Phase 2 design |
| 2 | What is the canonical serialization format for the spec? (JSON? YAML? Both?) | Phase 2 design |
| 3 | Does the IR need to be a separate type, or can it be the validated domain model with resolved tokens? | Phase 2 design |
| 4 | How do component token bindings reference the existing DTCG taxonomy? (Path-based? Type-aware?) | Phase 2 design |
| 5 | Should the three Button compositions (WithText, WithIcon, WithTextAndIcon) be separate spec entries or one component with slot-based composition? | Phase 2 design |
| 6 | What is the CSS scoping strategy for generated components? (BEM? @scope? data-attributes?) | Phase 2 design |
| 7 | How does the existing `gecco-ui-architecture` skill's three-layer model reconcile with the kernel prompt's five layers? | Phase 2 design (update skill) |
| 8 | Should the component pipeline be a new `gecco component` subcommand or extend the existing one? | Phase 3 implementation |

---

## 7. Smallest Coherent Implementation Plan

```
Phase 2 (Design):
  1. Define the canonical spec schema (Rust types + JSON Schema)
  2. Design the IR (or confirm domain model IS the IR)
  3. Define token binding format
  4. Define CSS generation strategy (layers, scoping)
  5. Update docs + skill to reflect five-layer model

Phase 3 (Button):
  1. Implement components-json parser (real parsing)
  2. Implement validation pipeline
  3. Implement token resolution for components
  4. Implement render-react (TSX + CSS)
  5. Implement render-hbs (HBS + CSS)
  6. Wire into CLI `gecco component` command
  7. Cross-target consistency tests

Phase 4 (Agent):
  1. Add agent capability metadata to spec
  2. Build component catalog generator
  3. A2UI adapter (research + minimal integration)

Phase 5 (Generalize):
  1. Extract patterns from Button
  2. Add second component family
  3. Documentation generation
```

---

## 8. Summary

The existing repository has a **working token pipeline** and a **scaffold component
domain** with broken/stub adapters. The kernel prompt's five-layer model maps cleanly
onto the existing hexagonal Rust workspace: extend `domain-components` for L1+L2+L4,
leverage the existing token pipeline for L3, and add a new application use case to
orchestrate the full spec→artifact pipeline.

The four parallel `packages/gecco-*` scaffolds we created earlier **violate the
kernel prompt's preservation rules** and should be removed. All work belongs in the
existing `packages/gecco-engine/crates/` workspace.

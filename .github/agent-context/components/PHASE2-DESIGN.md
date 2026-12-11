# Phase 2: Architecture & Specification Design

> Deliverable for **Phase 2** of `gecco-components-prompt.md` §15.
> Historical design, written for the former `packages/gecco-engine/crates/`
> workspace. For current locations see the [repository map](../../../docs/architecture/repository-structure.md).
> The four parallel `packages/gecco-*` scaffolds have been removed.

---

## 1. Canonical Component Specification

### 1.1 Format decision: JSON is canonical

| Alternative | Verdict |
|---|---|
| **JSON** (canonical) | ✅ Chosen. Matches DTCG convention, matches the existing `components-json` adapter, trivially machine-readable for agents/protocols (A2UI is JSON-based), deterministic serialization. |
| YAML (authoring convenience) | Deferred. Can be added later as an inbound adapter alias if a real need appears (KISS). |
| Custom DSL | ❌ Rejected. Highest authoring cost, no tooling ecosystem, worst for agent interoperability. |
| Mitosis JSX authoring | ❌ Rejected as canonical form (per `gecco-ui-architecture` skill: inspiration, not dependency). |

**One authoritative representation.** The Rust domain types in `domain-components`
are the canonical model; JSON is its serialization. A JSON Schema document will be
generated from / validated against the same shape (single source of truth, no drift).

### 1.2 Versioning strategy

Three independent version axes:

| Axis | Field | Meaning |
|---|---|---|
| Schema version | `"$schema": "gecco/component-spec/1"` | The spec *format* itself. Breaking format changes bump this. |
| Component version | `"version": "1.0.0"` (semver) | The component's public contract. Minor = new optional prop/composition; major = breaking contract change. |
| IR version | internal constant in the compiler | The normalized representation format (not exposed to spec authors). |

Compatibility rules:
- The compiler accepts a declared set of schema versions (currently `1`).
- Unknown fields: rejected by default (the existing `JsonConfig.allow_unknown_fields`
  becomes a real, explicit opt-in for forward compatibility).
- Deprecation: components carry `deprecated: { since, replacement }` metadata.

### 1.3 Specification document shape (draft)

```jsonc
{
  "$schema": "gecco/component-spec/1",
  // ── Identity & metadata (all layers) ──
  "id": "button",                    // stable, kebab-case identifier
  "name": "Button",                  // display name
  "version": "1.0.0",
  "description": "Triggers an action when activated.",
  "category": "action",              // for catalog grouping/discovery

  // ── L2: Universal Templates (semantic structure) ──
  "structure": {
    "root": {
      "element": "button",           // semantic HTML element (native-first)
      "attributes": {                // static + property-bound attributes
        "type": { "$prop": "type" }  // bound to a property (see §1.4)
      },
      "children": [                  // ordered element/slot tree
        { "slot": "icon" },          // optional content region
        { "slot": "content" }        // required content region (text)
      ]
    }
  },

  // ── Public contract: properties (all layers consume these) ──
  "properties": {
    "label":   { "type": "string", "required": true },
    "variant": { "type": "enum", "values": ["primary","secondary","tertiary"],
                 "default": "primary" },
    "size":    { "type": "enum", "values": ["sm","md","lg"], "default": "md" },
    "disabled":{ "type": "boolean", "default": false },
    "loading": { "type": "boolean", "default": false },
    "icon":    { "type": "string" },          // icon identifier (optional)
    "iconPosition": { "type": "enum", "values": ["start","end"],
                      "default": "start" }
  },

  // ── L1: Headless Interaction (behavior, framework-independent) ──
  "interaction": {
    "activation": "native",          // native element activation; no custom click logic
    "states": [                      // independent, non-exclusive interaction facts
      { "name": "hover",  "source": "css-native" },   // :hover — no JS needed
      { "name": "focus",  "source": "css-native" },   // :focus-visible
      { "name": "active", "source": "css-native" },   // :active
      { "name": "disabled","source": "attribute",    // [disabled] — from prop
        "prop": "disabled" },
      { "name": "loading","source": "attribute",     // [data-loading] — from prop
        "prop": "loading" }
    ],
    "events": [
      { "name": "press",              // emitted on activation when not disabled/loading
        "condition": { "notState": ["disabled","loading"] } }
    ],
    "keyboard": { "activationKeys": ["Enter", "Space"] },  // native button behavior
    "focus": { "visible": true }      // :focus-visible ring via styling layer
  },

  // ── Accessibility (explicit, machine-readable, enforceable) ──
  "accessibility": {
    "role": "native",                // native <button> semantics; no ARIA role needed
    "accessibleName": {              // how the accessible name is derived
      "sources": ["label", "icon"]   // label text, else icon's accessible name
    },
    "constraints": [
      { "id": "icon-only-requires-name",
        "rule": { "when": { "prop": ["icon"], "notProp": ["label"] },
                  "require": { "attr": "aria-label" } },
        "message": "Icon-only buttons must have an accessible name." }
    ]
  },

  // ── L3: Token-to-CSS Binding (references only; values live in token domain) ──
  "styling": {
    "scope": "button",               // CSS scope identifier → .gecco-button / [data-gecco=button]
    "base": {                        // always-applied token bindings (css-property → token path)
      "font-family": "typography.fontFamily.sans",
      "font-size":   { "$variant": "size", "$token": "typography.fontSize.{value}" },
      "padding-block":   { "$variant": "size", "$token": "spacing.y.{value}" },
      "padding-inline":  { "$variant": "size", "$token": "spacing.x.{value}" },
      "border-radius":   { "$variant": "size", "$token": "radius.{value}" }
    },
    "variants": {                    // variant → token bindings (merged over base)
      "primary":   { "background-color": "colors.action.primary",
                     "color": "colors.text.onActionPrimary" },
      "secondary": { "background-color": "colors.action.secondary",
                     "color": "colors.text.onActionSecondary" },
      "tertiary":  { "background-color": "transparent",
                     "color": "colors.action.tertiary" }
    },
    "states": {                      // interaction state → token bindings (L1×L3 handshake)
      "hover":    { "background-color": { "$variant": "variant",
                                          "$token": "colors.action.{value}Hover" } },
      "focus":    { "outline-color": "colors.focus.ring",
                     "outline-width": "border.width.focus" },
      "disabled": { "opacity": "opacity.disabled", "pointer-events": "none" },
      "loading":  { "opacity": "opacity.loading" }
    }
  },

  // ── L4: Scoped Compositions (reusable, independently importable) ──
  "compositions": [
    { "id": "button-with-text",
      "description": "Button with visible text label.",
      "slots": { "content": { "required": true }, "icon": { "required": false } },
      "constraints": [] },
    { "id": "button-with-icon",
      "description": "Icon-only button.",
      "slots": { "icon": { "required": true }, "content": { "required": false } },
      "constraints": [ "icon-only-requires-name" ] },   // references a11y constraint
    { "id": "button-with-text-and-icon",
      "slots": { "content": { "required": true }, "icon": { "required": true } } }
  ],

  // ── Compilation targets & capability model ──
  "targets": [
    { "name": "react",      "capabilities": ["events","slots","states"] },
    { "name": "handlebars", "capabilities": ["events","slots","states"] }
  ],

  // ── AI-agent capability metadata (derived-safe; explicit where constrained) ──
  "agent": {
    "instantiable": true,
    "requiredProps": ["label"],                 // or derived from properties
    "allowedActions": ["press"]
  }
}
```

### 1.4 Binding syntax (the small handshake)

The spec uses a minimal, closed set of binding operators — **no executable code**:

| Operator | Meaning |
|---|---|
| `"$prop": "name"` | Value comes from a declared property at runtime. |
| `"$variant": "propName"` + `"$token": "path.{value}"` | Select a token path by property value (variant/size dispatch). |
| Plain string matching a token path | Static token reference. |

This is the entire expression language. Anything else fails validation with an
explicit diagnostic. (Kernel prompt: "Avoid arbitrary executable code.")

---

## 2. Five-Layer Model → Rust Workspace Mapping

Per kernel prompt §3.1, the five layers are **conceptual responsibility boundaries**,
not separate crates. Mapping onto the existing hexagonal workspace:

| Layer | Spec section(s) | Rust home | Status |
|---|---|---|---|
| L1 Headless Interaction | `interaction` + `accessibility` | `domain-components` (new types) | Extend |
| L2 Universal Templates | `structure` + slots | `domain-components` (new types) | Extend |
| L3 Token-to-CSS Binding | `styling` (references only) | `domain-components` (binding types) + **existing token domain** for resolution + new CSS renderer adapter | Extend + 1 new adapter |
| L4 Scoped Compositions | `compositions` | `domain-components` (new types) | Extend |
| L5 Domain Assembly | — (consumer concern) | Not a compiler responsibility. Compiler *supports* it via scoped CSS + no global side effects. Documented only. | Docs |

**Reconciliation with the `gecco-ui-architecture` skill (3 layers):**
The skill's Functionality/Markup/Styling map to L1/L2/L3. The kernel prompt refines
this into five layers by splitting composition (L4) out of markup and adding the
consumer-side assembly layer (L5). The skill will be updated to reference the five-layer
model while keeping its three *frontend artifact* layers (functionality/markup/styling)
as the output-side view. No conflict — different axes: five layers = spec responsibilities;
three artifacts = generated output kinds.

---

## 3. Domain Model Design (`domain-components`)

The existing `Component`/`Property`/`State`/`Slot` types are a starting scaffold.
They will be **evolved in place** (same crate, same public names where stable) into:

```rust
// Identity & metadata
pub struct ComponentSpec { schema_version, components: Vec<Component>, metadata }
pub struct Component {
    id, name, version, description, category, deprecated: Option<Deprecation>,

    // L2
    structure: Structure,          // element tree with slots (replaces flat slots vec)

    // Public contract
    properties: BTreeMap<String, Property>,   // sorted for determinism (HashMap → BTreeMap)

    // L1
    interaction: Interaction,      // states (independent facts), events, keyboard, focus

    // Accessibility
    accessibility: Accessibility,  // role, name derivation, constraints

    // L3 (references only — no values)
    styling: Styling,              // scope, base/variant/state token bindings

    // L4
    compositions: Vec<Composition>,// each independently importable

    // Compilation
    targets: Vec<TargetDeclaration>,

    // Agent metadata
    agent: AgentCapabilities,
}
```

Key domain invariants (enforced by `validate`):
1. Every `$prop`/`$variant` reference names a declared property. (semantic)
2. Every token path is syntactically valid; resolution happens in the application layer against a provided registry (token-reference level).
3. `default_state`/state names are unique; state sources are from a closed enum (`css-native`, `attribute`, `js`).
4. Compositions reference only declared slots; a composition may NOT add interaction states, events, or accessibility constraints beyond the base (L4 rule: "must not silently change the underlying component's behavioral or accessibility contract").
5. Icon-only compositions must reference an accessible-name constraint (Button-specific rule lives in the spec, enforced generically).
6. Determinism: all collections are `BTreeMap`/sorted `Vec`; no `HashMap` in serialized output.

**Existing types:** `Property` gains `values: Option<Vec<Value>>`, `nullable`;
`State.overrides` (free-form string map) is **replaced** by the structured
`Interaction.states` with typed sources — this is a breaking change to the scaffold,
acceptable because nothing consumes it yet (stubs only).

---

## 4. IR Decision

**A canonical IR is justified and required.** Rationale:
- Two targets (React, Handlebars) must derive from *identical* validated semantics (§12.1).
- Token references must be resolved exactly once, not per-backend.
- Target capability checks (supported/partial/unsupported/fallback) happen once, against the IR.

**Shape:** `CompiledComponent` in `domain-components`:
- The validated spec, with: token bindings resolved to concrete values (from the injected token registry), compositions flattened into standalone components, capability gaps annotated per target.
- Derived from the spec; never hand-maintained (kernel prompt §6.2).
- Distinguishes compile-time info (structure, resolved styles) from runtime data (props passed at use-site).

The existing `ComponentRenderer` port signature changes:
```rust
// before (scaffold): render_component(&self, spec: &ComponentSpec) -> Result<String>
// after:             render_component(&self, compiled: &CompiledComponent, target: &TargetProfile) -> Result<RenderedArtifact>
```
`RenderedArtifact` = `{ code: String, css: Option<String>, auxiliary_files }`.
This is a deliberate evolution of the scaffold port (permitted: "evolve scaffold ports deliberately instead of preserving success-shaped no-op implementations" — `gecco-ui-architecture` skill).

---

## 5. Application Layer: New Crate `application/components`

**Decision: yes, a new crate.** Justification (kernel prompt §7.2): the component
use cases are genuinely different from token use cases and belong to a different
bounded context. The existing `application/tokens` is token-specific (build_project,
validate_project for tokens). Mirroring the established pattern:

```
crates/application/components/   → application-components
  use cases:
    load_component      (via ComponentSpecSource port)
    validate_component  (9-level pipeline, §6)
    resolve_component   (token resolution via injected TokenResolver port → CompiledComponent IR)
    compile_component   (IR → per-target artifacts via ComponentRenderer ports)
```

No filesystem/network/CLI code. Dependencies point inward: `domain-components`,
`domain-tokens` (for resolved token values at the context boundary), ports.

**Ports added/changed:**
| Port | Change |
|---|---|
| `ComponentSpecSource` (inbound) | **Fixed**: `parse_spec(&self, input: &str) -> Result<ComponentSpec>` (was `Result<()>`) |
| `ComponentRenderer` (outbound) | **Evolved**: takes `CompiledComponent` + `TargetProfile` (see §4) |
| `TokenResolver` (outbound, new) | Resolves a token path against a registry → value. Implemented by an adapter wrapping the existing `domain-tokens` resolution. This is the explicit cross-context boundary (skill: "Model the cross-context boundary explicitly"). |
| `ComponentCatalogProvider` (outbound, Phase 4) | Deferred — only when agent catalog work starts. |

**CLI:** the existing `gecco component` command is extended (not replaced):
it currently reads a file directly via `std::fs` in the command module — this moves
behind the `ComponentSpecSource` port (hexagonal fix). New flags: `--target react|handlebars`,
`--tokens <path>` (token registry for resolution), `--out <dir>`.

---

## 6. Validation Pipeline (9 levels, kernel prompt §5.4)

Implemented in `domain-components` (pure) + `application/components` (orchestration):

| # | Level | Where | Checks |
|---|---|---|---|
| 1 | Syntax | adapter (JSON parse) | Well-formed JSON, `$schema` present |
| 2 | Schema | domain (typed deserialization) | Required fields, field types, closed enums |
| 3 | Type | domain | Property value types vs. declared types; binding operator validity |
| 4 | Semantic | domain | `$prop`/`$variant` references resolve to declared properties; state names unique; default values within `values` |
| 5 | Token reference | application (via `TokenResolver`) | Every token path exists in the provided registry; type-compatible (color binding ≠ spacing value) |
| 6 | Composition | domain | Slot references valid; no contract escalation (L4 rule) |
| 7 | Accessibility | domain | Name-derivation sources exist; constraint rules well-formed; icon-only ⇒ name source present |
| 8 | Target compatibility | application (per `TargetProfile`) | Capability gaps → explicit diagnostics, never silent drops |
| 9 | Agent capability | domain (Phase 4) | Instantiation constraints satisfiable; no executable content |

Diagnostics: a typed `Diagnostic { severity: Error|Warning|Info, code, message, path }`
type in `domain-components`. Validation is deterministic (sorted iteration).

---

## 7. L3: Token Binding & CSS Generation Strategy

**The existing DTCG token pipeline remains authoritative.** Components reference
tokens by path; the `TokenResolver` port (implemented over `domain-tokens`) resolves
them. No duplicate token definitions, no hardcoded values in specs.

**Generated CSS is target-independent.** One shared renderer emits the same scoped,
layered CSS for React and Handlebars (consistency requirement). New adapter:

```
crates/adapters/outbound/render-component-css/   → render-component-css
  implements a ComponentCssRenderer port (or reuses TokenRenderer-shaped contract)
```

CSS shape (per `gecco-ui-architecture` skill, verified in the experiment):
```css
@layer tokens, components;

@layer components {
  [data-gecco="button"] {                    /* scope: low specificity, no global resets */
    /* base bindings → custom properties (token values resolved at build time) */
    --gecco-button-bg: var(--colors-action-primary);   /* or resolved literal, see below */
    ...
  }
  [data-gecco="button"][data-variant="primary"] { ... }
  [data-gecco="button"]:hover { ... }        /* css-native states */
  [data-gecco="button"][disabled] { ... }    /* attribute states */
}
```

**Open sub-decision (resolve in Phase 3):** emit `var(--token)` references
(consumers must load the token CSS) vs. resolved literals (self-contained).
Leaning: **`var()` references** — keeps theming live and avoids duplicating token
values into component CSS; the distribution layer (later) will document that consumers
import both artifacts.

Scoping: `[data-gecco="<id>"]` attribute selector (works in React, Handlebars, and
plain HTML alike; no BEM class coupling between markup and CSS).

---

## 8. Target Capability Model

```rust
pub struct TargetProfile {
    pub name: String,                    // "react" | "handlebars" | ...
    pub capabilities: Vec<TargetCapability>,  // events, slots, states, css-native-states, ...
    pub fallbacks: Vec<FallbackRule>,     // documented substitutions only; never silent drops
}
```

The compiler checks the IR against the profile during `resolve_component`. Any gap
produces an explicit diagnostic (kernel prompt §12.2: "report incompatibilities rather
than silently dropping functionality").

Initial profiles:
- **React**: full capability set (events, slots, states, conditional rendering).
- **Handlebars**: events via data-binding helpers, slots via block params; `css-native`
  states fully supported (pure CSS); JS-driven states would need a documented fallback.

---

## 9. AI-Agent Capability Metadata (Phase 4, designed now)

The `agent` section of the spec is **derived-first**: identity, description,
properties (types/defaults/values), events, slots, and accessibility constraints are
all already in the spec — the catalog generator projects them. Only *constraints* that
aren't structurally derivable (e.g., "instantiable: false", allowlisted actions) are
authored explicitly. This satisfies §10.1 without a second source of truth (§5.3:
"derive public metadata ... from the same validated contract").

Safety rules (kernel prompt §16 AI safety) are enforced in validation level 9:
no executable strings, no raw HTML injection points outside declared slots,
content in slots is escaped by target adapters.

---

## 10. Protocol Boundaries (Phase 4 — assessment only for now)

| Protocol | Role | Boundary |
|---|---|---|
| **A2UI** | Primary: declarative agent-generated UI | Outbound adapter `protocol-a2ui` (Phase 4): maps GECCO catalog + component instances → A2UI declarative trees. Explicit mapping table; lossy transformations documented. |
| **AG-UI** | Complementary: agent↔application event stream | Not part of the component model. Integration = how AG-UI events trigger GECCO component actions/events. Assessed in Phase 4, not conflated with rendering. |
| **WebMCP** | Capability exposure to agents | The component catalog (derived, §9) is the WebMCP surface. No protocol code in Phase 2/3. |

None of these touch the canonical spec or domain model — all are adapters behind ports
(kernel prompt §11: "Do not make an external protocol the canonical GECCO architecture").

---

## 11. Button: Three Compositions from One Spec

One canonical `button` spec (shape in §1.3) with three L4 compositions:

| Composition | Slots | Import (later, npm) |
|---|---|---|
| `button-with-text` | content (required), icon (optional) | `gecco/react/button-with-text` |
| `button-with-icon` | icon (required), content (optional) + a11y constraint active | `gecco/react/button-with-icon` |
| `button-with-text-and-icon` | both required | `gecco/react/button-with-text-and-icon` |

All three share the base Button's interaction, accessibility, and styling contracts
(kernel prompt §8.1). The compiler emits each composition as an independently
importable artifact; the base `button` is also emitted (it's a valid composition of
its own structure).

**Scope discipline (per skill):** the first Button is text-only native `<button>` —
required accessible label, `type` defaulting to `"button"`, disabled + loading as
attribute states, native activation. No invented state machine for what the platform
provides natively. The three compositions above are the *only* initial scope; no
variant matrix beyond primary/secondary/tertiary, no links, no icon-only complexity
beyond the a11y constraint.

---

## 12. Documentation Updates (Phase 2 item 10)

| Document | Change |
|---|---|
| `.github/agent-context/components/ARCHITECTURE.md` | Rewrite around the five-layer model + Rust workspace mapping (replaces our earlier generic version) |
| `.github/agent-context/components/SPECIFICATION.md` | Replace with the §1.3 canonical spec design (replaces our earlier draft) |
| `.github/agent-context/components/TOKEN_SYSTEM.md` | Trim to the component-relevant view: token binding syntax, resolution via `TokenResolver`, CSS cascade strategy. The full token system is documented in `nodejs/apps/docs-developer` (no duplication). |
| `.github/agent-context/components/README.md` | Update: point at the Rust workspace, note npm distribution is a later deliverable. |
| `.github/skills/gecco-ui-architecture/SKILL.md` | Add five-layer reference; keep three-artifact view. |
| `nodejs/apps/docs-developer/.../decisions/` | New ADR: "Component specification schema v1 + IR" (per skill: record durable schema/IR decisions in an ADR). |
| `.github/agent-context/context.md` + `active-task.md` | Update component-domain status from "scaffold" to reflect Phase 2/3 progress. |

---

## 13. Summary of Structural Changes (for approval)

| # | Change | Type |
|---|---|---|
| 1 | Remove `packages/gecco-{spec,tokens,engine,adapter-react}` | ✅ Done (cleanup) |
| 2 | Evolve `domain-components` types (structure, interaction, a11y, styling bindings, compositions, targets, agent) | Breaking to scaffold (safe: stubs only consume it) |
| 3 | Fix `ComponentSpecSource::parse_spec` signature in `port-inbound` | Breaking to scaffold (safe) |
| 4 | Evolve `ComponentRenderer` signature in `port-outbound` (+ `RenderedArtifact`, `TargetProfile`) | Breaking to scaffold (safe) |
| 5 | New port `TokenResolver` in `port-outbound` + adapter over `domain-tokens` | New (explicit cross-context boundary) |
| 6 | New crate `application/components` (load/validate/resolve/compile use cases) | New (mirrors `application/tokens` pattern) |
| 7 | Implement real parsing in `components-json` adapter | Fill stub |
| 8 | New adapter `render-component-css` (shared, target-independent CSS) | New |
| 9 | Implement `render-react` + `render-hbs` for real | Fill stubs |
| 10 | Extend CLI `gecco component` (port-based file read, `--target`, `--tokens`, `--out`) | Extend |
| 11 | Architecture tests: add component crates to the dependency-policy checks in `application/tokens/tests/architecture.rs` (or a sibling test) | Extend |
| 12 | Documentation updates per §12 + ADR | Docs |

**Nothing in the working token pipeline changes.** No new token system, no parallel
architecture. The component work is additive within the established hexagonal layout.

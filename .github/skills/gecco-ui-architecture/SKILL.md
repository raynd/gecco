---
name: gecco-ui-architecture
description: Design or experiment with Gecco component specifications, CEM interoperability, DTCG compound token bindings, framework-neutral Rust models, multi-target frontend generation, layered CSS, or AI-ready component contracts. Start with the single Button experiment.
---

# Gecco UI architecture

## Scope and current reality

Use this skill for component specification and compiler work, not just styling
a Storybook specimen. Pair it with `gecco-architecture`; use `gecco-token-pipeline`
for token changes and `gecco-ui-docs` for previews and documentation.

The direction is a Rust-first, specification-driven frontend compiler.
This is an experimental direction, not an implemented product contract.
The immediate scope is one Button. Do not start a component library, general
template language, plugin system, or multi-framework runtime in anticipation.

Before changing anything, read:

- `.github/agent-context/context.md` and `active-task.md`.
- `rust/engines/ui-component-generator/crates/domain-components/src/lib.rs`.
- The component ports and the `components-json` (spec source), `render-react`/
  `render-hbs` (targets) and `render-component-css` (shared companion CSS)
  adapters — the `gecco component` pipeline works for the Button PoC; read
  `active-task.md` for the known generated-output defects before building on it.
- `nodejs/apps/components-sandbox/README.md` and relevant Button code.
  The hand-authored sandbox is prior art, not generated output. Its token values
  are provisional; do not copy its large variant matrix into the first spec.

## Standards have different responsibilities

1. **CEM describes the public interface.** Use Custom Elements Manifest as a
   reference for properties, attributes, events, slots, CSS custom properties
   and exposed parts. Its analyzer extracts metadata from implementation;
   it does not generate an implementation from a manifest. CEM alone does not
   specify a render tree, interaction behavior or token-to-style bindings.
   CEM compatibility does not require every output to be a custom element.
2. **DTCG describes design values.** Use standard typed tokens, aliases and
   composite types where appropriate, such as typography, border and shadow.
   A DTCG group organizes tokens; it is not itself a composite token.
   Neither is a complete component specification. Do not invent a standard
   `$type: component` or place executable behavior in tokens. Keep Gecco-only
   bindings in an explicit component contract or documented, namespaced
   extensions, never in undocumented additions to standard token values.
3. **The component model supplies the missing semantics.** Describe structure,
   behavior contracts and token bindings without assuming React, a template
   engine or a CEM class/module layout. Take Mitosis's one-source/multiple-target
   approach as inspiration, not a dependency or a commitment to JSX authoring.

Choose one authoring authority for each concern. Derive public metadata and
target artifacts from the same validated contract; do not hand-maintain matching
CEM, framework prop definitions and AI catalogs as competing sources of truth.
Document unsupported CEM/DTCG features explicitly rather than claiming complete
standards support.

## Hexagonal compiler boundaries

The intended flow is:

```text
component specification + token contracts
  -> parsing and validation
  -> framework-neutral component model
  -> target-specific lowering
  -> markup / styles / behavior bindings / public metadata
```

- **Component domain:** typed component identity, semantic structure, content
  slots, public inputs/events, constraints and design-token references. Add Rust
  structs/enums only when the Button requires them. The current model is a
  starting scaffold, not a finished IR.
- **Token domain:** token types, aliases, expressions and the viewport contract.
  Components reference its published contracts; do not duplicate resolution or
  copy token-domain internals into component types. Model the cross-context
  boundary explicitly, rather than coupling both bounded contexts for reuse.
- **Application:** use-case sequencing and cross-contract validation through
  injected dependencies. No filesystem, network, CLI or framework code.
- **Adapters:** parse external formats, translate framework conventions, render
  target syntax and deliver artifacts through ports. Wire them in `composition-components`.

Do not treat directory names as dependency direction. Reuse an existing port
only if its contract fits; evolve scaffold ports deliberately instead of
preserving success-shaped no-op implementations. Avoid a new crate or port
without a concrete boundary. Keep errors contextual and output deterministic.
Record durable schema, IR and dependency decisions in an ADR before treating
an experimental shape as a stable public contract.

## Three decoupled frontend layers

- **Functionality:** interaction semantics, public events and any required state
  transitions. Prefer native browser behavior; add a pure state model only for
  behavior the native element cannot supply. Framework/DOM bindings are adapters.
- **Markup:** semantic elements, content composition and explicit accessibility
  relationships. Structure must not depend on brand styling or framework hooks.
- **Styling:** token bindings and CSS for layout, appearance and visual states.
  Read native states or stable attributes; do not infer behavior from CSS classes.

Keep the handshake small: declared props, events, slots/parts and state hooks.
Separate bare semantic primitives from token-styled compositions. Avoid boolean
variant matrices and a monolithic all-purpose Button. Independent interaction
facts, such as focus and hover, must not be collapsed into mutually exclusive
states just to simplify styling.

Use cascade layers, not atomic/utility-class generation. A possible CSS shape,
to verify in the experiment rather than impose as an existing repository rule:

```css
@layer tokens, components;
@layer components {
  @layer base, layout, appearance, state;
}
```

Use component-scoped custom properties backed by design tokens, low-specificity
selectors and `@scope` where the supported browser baseline permits it. Keep
layout, appearance and state rules distinguishable without creating extra files
for their own sake. Avoid global element resets and `!important` workarounds.
Inspect existing integration: unlayered normal CSS outranks layered normal CSS;
declaring layer order does not move unlayered foundations into those layers.

Responsive component styles consume the existing `domains.viewports` contract.
Do not add per-component breakpoint lists, name translations or fallback widths.
Do not assume every current DTCG composite or component token path is supported;
verify parsing, projection and actual generated artifacts first.

## AI-ready means explicit, constrained contracts

Make the same component contract understandable to tools and humans: stable
identity/versioning, purpose, typed inputs and defaults, finite choices where
appropriate, slots, events, accessibility constraints and token references.
Derive machine-readable descriptions and valid examples from that contract.
Add metadata only when a consumer or the Button experiment demonstrates a need.

For future generative UI, prefer declarative compositions of approved components
with validated props/content and allowlisted action identifiers. Validate missing
labels, unknown components/props, invalid combinations, token references and
child constraints before rendering. Do not evaluate model-supplied code, event
handler source, arbitrary module paths or raw HTML as a shortcut. Target adapters
must escape content and apply target-specific binding rules.

Do not build an agent API, inference service or orchestration platform now.
An inspectable contract is the first capability; generated output still needs
accessibility and interaction verification.

## First vertical slice: one Button

1. Start with a text-only, native `<button>`: required accessible label/content,
   disabled behavior, an explicit native `type` defaulting to `button`, and native
   activation. Preserve keyboard, focus and form semantics. Do not invent
   redundant ARIA roles or a state machine for native click behavior.
2. Specify only its actual public interface, semantic node/content slot and
   token bindings. Bind appearance, spacing and typography to existing tokens.
   Native focus/hover/active/disabled styling belongs in the visual layer.
   Icon-only, loading, links and large variant sets require later use cases.
3. Produce the smallest end-to-end Rust CLI experiment for one target, preferably
   native HTML plus shared layered CSS. Add runtime code only if genuinely
   required. Keep provisional files in `nodejs/apps/components-sandbox`
   and do not overwrite existing Button experiments or change token CLI behavior.
4. Prove a second target from the same semantic contract before describing the
   design as demonstrated multi-target generation. React is a candidate, not an
   excuse to put JSX or React event types in the domain. Do not implement all
   candidate stacks at once.
5. Verify invalid contracts fail explicitly, token references resolve, generated
   output is deterministic and any target code compiles. Exercise native
   keyboard activation, disabled non-activation, accessible naming, focus
   visibility and form type behavior. Test actual artifacts, not just structs
   or renderer registration.

For Rust changes, run focused crate tests and the application dependency-policy
tests; broaden to workspace tests when boundaries change. Run the sandbox's own
lint, typecheck, tests and build when changing it. Keep checks offline unless live
Figma work is explicitly authorized. Distinguish hand-authored examples,
generated artifacts, accepted decisions and unproven ideas in every handoff.

## References

- [CEM analyzer getting started](https://custom-elements-manifest.open-wc.org/analyzer/getting-started/)
- [CEM schema](https://github.com/webcomponents/custom-elements-manifest)
- [DTCG format 2025.10](https://www.designtokens.org/tr/2025.10/format/)
- [Mitosis overview](https://mitosis.builder.io/docs/overview/)

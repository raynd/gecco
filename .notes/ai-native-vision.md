# AI-Native Design System Vision

> **Status:** aspirational / long-term. Nothing here is scheduled work — see
> the Roadmap in `.notes/README.md` for what's actually planned. This is a
> condensed English summary of the original strategic memo (kept in git
> history); repetitive diagram restatements were trimmed, the core thesis
> and roadmap were kept.

## Thesis

GECCO's first job is a **Figma → technical artifacts** accelerator (CSS,
CSS-in-JS, TS/JS, JSON, framework outputs). The more interesting long-term
framing is not "Figma → CSS converter" but a **design-system compiler**: it
produces a semantic design model, and technical *and* AI-relevant artifacts
are both just outputs of that one model.

Frontend is shifting from `Design → Components → UI → Human` toward
`Design → Semantics → UI + Capabilities → Human + Agent`. Component
libraries today (Radix, shadcn/ui, Zag.js, MUI, Headless UI) optimize for
human developers. The next generation also needs to be legible to AI agents —
not "seeing pixels," but understanding a structured model of UI *and*
capabilities (search, filter, edit, submit, confirm, navigate).

## Why this is becoming real

The browser itself is gaining agent-facing surface area (e.g. WebMCP: web
apps expose named tools with input schemas). Instead of an agent driving a
page like a human (find button → click → wait → read), it can call a
capability directly (`searchProducts({ category, size })`). The UI stays
important for humans; a machine-readable **capability layer** is added
alongside it, not instead of it.

## The key architectural consequence

**Don't use CSS as GECCO's internal model.** Not `Figma → CSS → done`, but
`Figma → Parser → Normalized Design Model (IR) → Compiler → CSS / TS / React / JSON / ...`.
CSS is one output among several; the internal model must stay
framework-independent. Concretely, an IR should carry more than today's flat
tokens:

```text
Design Model
 ├── Tokens, Collections, Modes, Themes   (already present in GECCO)
 ├── Semantics, Components, States        (partial — see below)
 └── Relationships, Capabilities           (not yet modeled)
```

**Tokens should carry semantics, not just values.** `color-blue-600: #2563eb`
is a visual fact; `{ name: "action.primary", value: "{color.blue.600}",
semanticRole: "primary-action", usage: ["button","link","cta"] }` is
semantic knowledge an agent (or a future theme) can reason about. The
existing primitive → semantic → intent → state alias chain
(`blue-600 → primary → button-primary → button-primary-hover`) is already
this shape and should be preserved rather than flattened to CSS variables.

**States are a first-class concept**, not just CSS pseudo-classes: a button
has human interaction states (default/hover/active/focus/disabled/loading/
error/success) and, in an agent-aware future, agent interaction states
(available/requires-confirmation/executing/completed/failed).

**UI and capability are separate concerns that share one implementation.** A
`searchOrders()` capability can be invoked through a human-facing
`SearchInput + Filter + Table` UI or directly by an agent
(`searchOrders({ customer, status })`) — the UI is not the only way to invoke
the underlying function.

## Target four-layer model

```text
BRAND        → colors / typography / spacing / radius
PRIMITIVES   → box / stack / grid / text / icon
COMPONENTS   → button / input / dialog / table
CAPABILITIES → search / edit / submit / confirm / filter / navigate / purchase
```

This reframes a design system from a *component library* into a *UI
capability platform*. Generative UI, in this model, does **not** mean "AI
invents arbitrary HTML/CSS" (bad for accessibility, security, brand/UX
consistency, testing, compliance). It means: constraints from the design
system stay deterministic, while composition of existing, approved building
blocks can be dynamic — for both human and agent runtimes.

## Phased roadmap (not scheduled — directional only)

1. **Foundation** — robust Figma API integration; collections, modes,
   aliases, references, themes, responsive values, naming, validation.
   *(Substantially done in GECCO today.)*
2. **Semantics** — primitive vs. semantic tokens, roles, intents, states,
   relationships.
3. **Components** — anatomy, variants, states, tokens, accessibility,
   interactions per component.
4. **Agent layer** — component model → capability model → agent schema
   (action/input/choice/confirmation/search/filter/navigation).
5. **Runtime** — one design system driving both a UI runtime and an agent
   runtime, so an agent can compose UI dynamically from controlled,
   approved building blocks.

## Guiding question

Not "how do we generate CSS as fast as possible?" but **"what semantic model
do we need so CSS is just one output today, and agent-facing UI can be
another output tomorrow?"** Getting that right keeps the door open to CSS,
CSS-in-JS, React, Web Components, Tailwind, JSON, MCP/WebMCP, generative UI,
and documentation/architecture tooling alike — all as outputs of the same
model, not bespoke rewrites.

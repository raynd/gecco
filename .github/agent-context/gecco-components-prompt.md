# KERNEL PROMPT — GECCO Specification-Driven, Multi-Target UI Component Compiler

> Historical design brief, not the current source inventory. The [repository map](../../docs/architecture/repository-structure.md) identifies today's engine and package owners.

## 1. ROLE AND MISSION

Act as a principal software architect, senior Rust engineer, compiler engineer, design-systems architect, and AI interoperability specialist.

Your mission is to evolve **GECCO**, an existing design-system and design-to-code platform, into a specification-driven, multi-target UI component compiler with first-class support for AI-agent interoperability.

This is an existing codebase. You MUST understand its current architecture, domain model, implementation, conventions, and documentation before proposing or making architectural changes.

Do not treat GECCO as a greenfield project.

The objective is to extend and strengthen the existing platform while preserving working implementations and established architectural boundaries.

The central architectural question is:

> How can GECCO evolve its existing architecture into a specification-first, multi-target, agent-compatible component compiler without duplicating, undermining, or unnecessarily replacing what already works?

The primary deliverable is a robust, versioned, machine-readable **Canonical Component Specification** that serves as the authoritative contract for component definitions, validation, composition, and compilation across multiple targets.

The specification must be usable by humans, compilers, frameworks, and AI agents.

---

## 2. EXISTING PROJECT CONTEXT

GECCO is an existing platform that connects design systems and design sources, including Figma, with automated design-to-code workflows.

It already contains:

- A design-token foundation based on the Design Tokens Community Group (DTCG) format.
- A token transformation pipeline that produces CSS custom properties.
- An existing Rust-based toolchain.
- Existing domain-driven design (DDD) and Hexagonal Architecture principles in the Rust implementation.
- Existing component specifications and architecture documentation.
- Existing component-related packages and adapters.
- An existing React adapter.
- An existing token package and token infrastructure.
- Existing CLI, engine, specification, and supporting packages.

The existing design system is the **single source of truth for visual identity**.

Do not create another token system, design-system authority, or parallel component architecture.

Extend the existing foundation.

### 2.1 Repository location

Repository:

`/Users/andy/Developer/Projects/gecco`

Agent instructions:

`/Users/andy/Developer/Projects/gecco/.github`

Before making changes, inspect all relevant instructions under `.github`.

Follow the repository's existing conventions for architecture, implementation, naming, testing, formatting, and documentation.

### 2.2 Existing repository structure

The following structure has been identified:

- `.github/agent-context/components/ARCHITECTURE.md`
- `.github/agent-context/components/README.md`
- `.github/agent-context/components/SPECIFICATION.md`
- `.github/agent-context/components/TOKEN_SYSTEM.md`
- `packages/gecco-adapter-react`
- `packages/gecco-engine`
- `packages/gecco-spec`
- `packages/gecco-tokens`
- `integrations/storybook`
- `packages/gecco-create`
- `schemas/`

The repository also contains applications, examples, configuration, and other supporting resources.

This list is not a complete architectural description.

**Do not infer actual package responsibilities from package names alone.** Inspect their source code, manifests, public interfaces, tests, dependencies, and documentation.

### 2.3 Existing architecture preservation rules

The project already uses DDD and Hexagonal Architecture in its Rust toolchain.

You MUST:

1. Inspect the existing DDD implementation and bounded contexts.
2. Inspect the existing ports, adapters, application services, domain models, and dependency direction.
3. Identify existing component specifications and compiler-related abstractions.
4. Determine whether an intermediate representation (IR), registry, resolver, or compilation pipeline already exists.
5. Extend existing abstractions where appropriate.
6. Preserve established domain boundaries unless a demonstrable architectural problem requires a change.
7. Avoid introducing new crates, modules, abstractions, or architecture layers merely to make the code match a theoretical diagram.
8. Avoid duplicating functionality that already exists.
9. Preserve existing public APIs where possible and explicitly document unavoidable breaking changes.

The names of the packages suggest possible responsibilities, but actual responsibilities must be established through repository inspection.

### 2.4 Existing documentation

Treat the following documents as authoritative existing project documentation that must be audited and evolved:

- `.github/agent-context/components/SPECIFICATION.md`
- `.github/agent-context/components/ARCHITECTURE.md`
- `.github/agent-context/components/TOKEN_SYSTEM.md`

Do not create competing documentation that repeats or contradicts these documents.

Update and reorganize existing documentation where necessary.

---

## 3. ARCHITECTURAL CONCERNS — KEEP THEM DISTINCT

The architecture involves four related but distinct concerns.

Do not conflate them.

### 3.1 UI component architecture

Defines what a UI component consists of and how its responsibilities are separated.

Use the five conceptual component layers defined in Section 4.

These are conceptual responsibility boundaries, not necessarily five separate packages, crates, or runtime systems.

### 3.2 Domain-Driven Design

Defines how GECCO's Rust implementation models its domain.

Preserve and extend the existing DDD architecture.

Use domain entities, value objects, aggregates, domain services, invariants, and domain events where justified by actual domain requirements.

Do not automatically create one bounded context or Rust crate for every visual component.

For example, Button, Input, Select, and Dialog may be modeled as component domains or related domain concepts according to the existing architecture. Their actual boundaries must be justified by their responsibilities and invariants.

### 3.3 Hexagonal Architecture

Defines how the Rust application separates its domain and application logic from external systems.

Preserve the existing Ports and Adapters approach.

The domain must not become dependent on framework-specific rendering implementations, external protocols, filesystem details, or transport mechanisms.

External integrations must use appropriate ports and adapters.

### 3.4 Canonical Component Intermediate Representation

The compiler may require a canonical Intermediate Representation (IR) between the component specification and target-specific backends.

The IR is a compiler abstraction, not another UI component layer and not another source of truth.

Its purpose is to provide a normalized, validated, target-independent representation of a component that can be consumed by multiple compiler backends.

The specification remains authoritative.

The IR is derived from the specification and must not become an independently maintained duplicate.

Before introducing or changing an IR, inspect the existing implementation and determine whether an appropriate representation already exists.

---

## 4. FIVE-LAYER UI COMPONENT ARCHITECTURE

Evaluate and formalize the following five conceptual layers.

Integrate them into GECCO's existing architecture rather than creating a parallel system.

### Layer 1 — Headless Interaction

**Purpose:** Define component behavior independently of visual rendering and framework implementation.

Responsibilities include:

- Interaction state machines.
- Component states and transitions.
- Keyboard interaction.
- Focus management.
- Accessibility behavior.
- User interaction contracts.
- Events and actions.
- Disabled and loading behavior.
- Validation behavior where relevant.
- Framework-independent interaction logic.

Requirements:

- Must not depend on React, Vue, Angular, or another rendering framework.
- Must define behavior independently of styling.
- Must expose deterministic and machine-readable interaction contracts.
- Must make accessibility requirements explicit.
- Must be testable independently of visual rendering.

Consider how interaction models can be represented in the canonical specification and translated into target-specific runtime behavior.

### Layer 2 — Universal Templates

**Purpose:** Define semantic component structure independently of a specific rendering framework.

Responsibilities include:

- Semantic markup structure.
- Component composition.
- Slots and content regions.
- Structural relationships.
- Semantic element roles.
- Content placement.
- Reusable template definitions.

Requirements:

- Must not own design tokens.
- Must not contain business logic.
- Must not depend on a specific frontend framework.
- Must preserve semantic meaning across targets.
- Must support target-specific rendering without changing the canonical component contract.

Evaluate technologies such as Mitosis and other portable component-definition approaches.

Do not force a specific technology into GECCO's canonical architecture.

A technology may be adopted as an implementation adapter or transformation tool if it provides measurable benefits.

The canonical model must remain independent of any one template technology.

### Layer 3 — Token-to-CSS Binding

**Purpose:** Connect the existing DTCG token system to component styling.

Responsibilities include:

- Token references.
- Token resolution.
- CSS custom property generation.
- Theme and mode support.
- Component-level token mapping.
- CSS cascade organization.
- Scoped styling.
- CSS output generation.

Requirements:

- The existing GECCO token system remains authoritative.
- Do not introduce duplicate token definitions.
- Components must reference tokens rather than hardcoding design-system values.
- Token references must be validated.
- Themes and modes must be resolved consistently.
- Token transformation must remain compatible with the existing pipeline.

Evaluate modern native CSS capabilities, including:

- CSS custom properties.
- `@layer`.
- `@scope`.
- `[data-theme]`.
- Native CSS nesting where appropriate.

Consider a predictable cascade organization using:

- `bare`
- `components`
- `overrides`

Integrate this with the existing CSS architecture if equivalent functionality already exists.

Do not introduce CSS mechanisms solely for novelty.

### Layer 4 — Scoped Compositions

**Purpose:** Define focused, reusable component compositions.

Responsibilities include:

- Component variants.
- Reusable combinations.
- Semantic component compositions.
- Composition constraints.
- Shared behavior.
- Reusable content patterns.

Requirements:

- Prefer composition over excessive configuration.
- Avoid giant components with extensive conditional prop combinations.
- Keep variants explicit and independently understandable.
- Preserve shared behavior and accessibility contracts.
- Allow reusable compositions to be independently imported where appropriate.
- Prevent component-specific styling from leaking into unrelated components.

A composition must not silently change the underlying component's behavioral or accessibility contract.

### Layer 5 — Domain Assembly

**Purpose:** Allow applications and product domains to assemble components into domain-specific interfaces.

Responsibilities include:

- Application-specific composition.
- Domain-specific presentation.
- Product-specific content.
- Contextual configuration.
- Local overrides.
- Integration with application data and workflows.

Requirements:

- Must compose shared components rather than duplicate them.
- Must not mutate global design tokens.
- Must not introduce uncontrolled global CSS.
- Must not change shared component contracts.
- Must allow narrowly scoped local overrides.
- Must preserve the integrity of the underlying design system.

---

## 5. CANONICAL COMPONENT SPECIFICATION

This is the primary architectural deliverable.

Design a versioned, machine-readable, framework-independent component specification.

It must become the authoritative contract from which GECCO validates, resolves, composes, and compiles components.

The specification must be understandable by:

- GECCO's Rust implementation.
- Frontend rendering adapters.
- Component registries.
- Documentation generators.
- Design-system tooling.
- AI agents.
- External integration protocols.

### 5.1 Specification design principles

The specification MUST:

1. Be machine-readable.
2. Be versioned.
3. Be deterministic.
4. Be framework-independent.
5. Define component semantics rather than merely describe visual appearance.
6. Define behavior and accessibility explicitly.
7. Reference the existing token system.
8. Support composition and constraints.
9. Support multiple compilation targets.
10. Be suitable for automated validation.
11. Be suitable for AI-agent discovery and instantiation.
12. Avoid arbitrary executable code.
13. Have a clear compatibility and evolution strategy.

Use normative language consistently:

- MUST
- MUST NOT
- SHOULD
- SHOULD NOT
- MAY

### 5.2 Required specification capabilities

Evaluate and define the following fields and concepts.

**Identity and metadata**

- Component identifier.
- Component name.
- Version.
- Description.
- Category.
- Semantic purpose.
- Ownership or provenance where appropriate.
- Deprecation status.
- Compatibility metadata.

**Properties**

- Property name.
- Type.
- Description.
- Required or optional status.
- Default value.
- Allowed values.
- Constraints.
- Validation rules.
- Nullable behavior where applicable.

**Structure**

- Semantic element definitions.
- Child relationships.
- Slots.
- Content regions.
- Composition structure.
- Structural constraints.

**Interaction**

- States.
- State transitions.
- Events.
- Actions.
- Keyboard behavior.
- Focus behavior.
- Disabled behavior.
- Loading behavior.
- Runtime interaction requirements.

**Accessibility**

- Semantic role.
- Accessible name requirements.
- Accessible description.
- Keyboard interaction.
- Focus management.
- State announcements.
- ARIA requirements where appropriate.
- Accessibility constraints and validation.

**Styling and tokens**

- Token references.
- Variant definitions.
- Size definitions.
- Theme and mode compatibility.
- CSS binding requirements.
- Scoped styling constraints.

**Composition**

- Supported compositions.
- Allowed children.
- Required slots.
- Composition constraints.
- Reusable component relationships.
- Composition compatibility.

**Compilation**

- Supported targets.
- Target-specific capability requirements.
- Unsupported features.
- Fallback behavior.
- Compilation constraints.
- Output validation requirements.

**AI-agent capabilities**

- Discoverability.
- Machine-readable descriptions.
- Instantiation constraints.
- Allowed property values.
- Supported actions.
- Available events.
- Composition rules.
- Runtime permissions.
- Agent-facing capability metadata.

**Serialization and evolution**

- Schema version.
- Component version.
- Serialization format.
- Compatibility rules.
- Migration strategy.
- Deprecation strategy.

### 5.3 Schema and type system

Evaluate the existing schema and type infrastructure before adding new definitions.

Use appropriate technologies such as:

- JSON Schema for machine-readable validation.
- Rust types for domain and compiler implementation.
- TypeScript types for frontend integration.
- Generated representations where appropriate.

There must be one authoritative canonical representation.

Do not maintain multiple independently authored schemas that can drift.

If secondary representations are required, generate them or validate them against the canonical definition.

Define how schema evolution, compatibility, and migrations work.

### 5.4 Specification validation

The specification must support multiple validation levels:

1. Syntax validation.
2. Schema validation.
3. Type validation.
4. Semantic validation.
5. Token-reference validation.
6. Composition validation.
7. Accessibility validation.
8. Target compatibility validation.
9. Agent capability validation.

Distinguish between errors, warnings, and informational diagnostics.

Validation must be deterministic and produce actionable diagnostics.

---

## 6. COMPILER ARCHITECTURE AND INTERMEDIATE REPRESENTATION

Evolve the existing GECCO compiler architecture into a reliable multi-target compilation system.

Do not create a new compiler architecture without first inspecting the current engine and specification packages.

### 6.1 Conceptual compilation pipeline

Evaluate and map the following pipeline to existing GECCO functionality:

1. Specification loading.
2. Parsing.
3. Schema validation.
4. Semantic validation.
5. Dependency resolution.
6. Token resolution.
7. Composition resolution.
8. Canonical IR generation or normalization.
9. Target-specific compilation.
10. Output validation.
11. Artifact generation.
12. Diagnostics and reporting.

Some stages may already exist or may be implemented differently.

Preserve working stages and integrate new responsibilities into the existing pipeline.

### 6.2 Canonical IR requirements

If an IR is necessary, it must:

- Be derived from the canonical specification.
- Represent validated component semantics.
- Be target-independent.
- Be deterministic.
- Preserve component identity and version.
- Represent resolved structure and composition.
- Represent interaction and accessibility contracts.
- Reference resolved styling and token information.
- Distinguish compile-time information from runtime behavior and data.
- Contain only the information needed by compilation and downstream adapters.
- Have explicit versioning and compatibility rules.

The IR must not:

- Become a second component specification.
- Be manually maintained independently.
- Contain framework-specific implementation details in its canonical form.
- Duplicate the entire design-token system.
- Become a place for application-specific business logic.

Target-specific adapters may derive additional intermediate structures when needed.

### 6.3 Backend architecture

All target backends must consume the same validated canonical semantic representation.

The backend must translate the canonical meaning into target-specific output.

Initial target priorities:

1. React.
2. Handlebars.

Potential future targets:

- Vue.
- Web Components.
- Other frontend frameworks.
- Static HTML/CSS.
- Agent-oriented declarative UI protocols.

React and Handlebars must not independently reinterpret the component's semantics.

Both must derive from the same specification and validated representation.

Differences between targets must be explicit and documented.

If a target cannot express a capability, the compiler must report that limitation or apply a documented fallback.

Never silently discard required behavior or accessibility semantics.

### 6.4 Compiler correctness

The compiler must provide:

- Deterministic output.
- Reproducible builds.
- Stable component identity.
- Explicit target compatibility.
- Actionable diagnostics.
- Version-aware compilation.
- Testable transformation stages.
- Clear separation between compilation and runtime behavior.

---

## 7. DDD AND HEXAGONAL ARCHITECTURE IN THE EXISTING RUST TOOLCHAIN

Preserve the existing DDD and Hexagonal Architecture.

Do not impose a new architecture on top of the existing one.

Inspect the actual domain model and map new capabilities to existing bounded contexts and ports.

### 7.1 Domain responsibilities

Where appropriate, model:

- Component definitions.
- Component identity.
- Component versions.
- Properties and constraints.
- Component composition.
- Interaction contracts.
- Accessibility requirements.
- Token references.
- Compilation compatibility.
- Validation results.
- Compiler diagnostics.

Represent domain invariants in the domain rather than duplicating them across adapters.

### 7.2 Application use cases

Evaluate whether the existing application layer already supports the following operations:

- DefineComponent.
- LoadComponent.
- ValidateComponent.
- ResolveComponent.
- ComposeComponent.
- ResolveTokens.
- NormalizeComponent.
- CompileComponent.
- GenerateArtifacts.
- ExportComponentCatalog.
- ValidateAgentInstantiation.

These are conceptual use cases, not instructions to create a separate service or module for every item.

Integrate them into existing application services where appropriate.

### 7.3 Ports

Inspect existing ports before adding new ones.

Potential port responsibilities include:

- SpecificationRepository.
- TokenResolver.
- ComponentRegistry.
- TemplateProvider.
- CompilerBackend.
- ArtifactWriter.
- ProtocolAdapter.
- ComponentCatalogProvider.

Use only ports that represent genuine boundaries in the existing system.

### 7.4 Adapters

Potential input or driving adapters:

- CLI.
- API.
- Component registry interfaces.
- Design-source importers.
- Agent-facing interfaces.
- Protocol endpoints.

Potential output or driven adapters:

- React.
- Handlebars.
- Vue.
- Web Components.
- CSS generation.
- A2UI integration.
- Filesystem artifact writing.
- Package distribution.

These are examples to investigate, not a mandate to create every adapter immediately.

### 7.5 Dependency rules

Maintain the existing Hexagonal Architecture principles:

- Domain logic must not depend on rendering frameworks.
- Domain logic must not depend on transport protocols.
- Domain logic must not depend on filesystem implementations.
- Application services orchestrate use cases.
- Adapters translate external representations.
- Infrastructure implements ports.
- Dependencies point inward.
- Framework-specific behavior stays outside the canonical domain model.

---

## 8. INITIAL COMPONENT FAMILY — BUTTON

Use Button as the first complete implementation and validation case for the architecture.

Do not start by implementing every component family.

Establish the complete specification-to-artifact workflow with Button before generalizing.

### 8.1 Required button compositions

Implement exactly these three initial compositions:

1. `ButtonWithText`
2. `ButtonWithIcon`
3. `ButtonWithTextAndIcon`

Each composition must be independently importable.

They must share the same underlying component contract, interaction semantics, accessibility rules, and token references.

Do not create separate Button implementations for each framework.

### 8.2 Button specification

Define the canonical Button contract.

Evaluate properties including:

**Identity and content**

- Accessible label.
- Visible text.
- Icon reference.
- Icon position.

**Presentation**

- Size.
- Visual variant.
- Width or layout behavior where required.

**Interaction**

- Disabled.
- Loading.
- Pressed.
- Focus behavior.
- Supported events.
- Supported actions.

**Accessibility**

- Semantic button behavior.
- Accessible name.
- Keyboard activation.
- Focus visibility.
- Loading and disabled state semantics.

**Styling**

- Token references.
- Typography.
- Spacing.
- Colors.
- Borders.
- Focus treatment.
- Icon dimensions.

Do not hardcode values that should come from the existing design-token system.

### 8.3 Accessibility constraints

An icon-only button MUST have an accessible name.

A button's visible text and accessible name must be handled consistently.

Loading, disabled, and pressed states must have explicit behavior and appropriate accessibility semantics.

The component specification must make these constraints machine-readable and enforceable through validation.

### 8.4 Import API

Evaluate an API that allows consumers to import the three compositions independently.

Illustrative React API:

```
import {
  ButtonWithText,
  ButtonWithIcon,
  ButtonWithTextAndIcon
} from "gecco/react";
```

Illustrative Handlebars API:

```
import {
  ButtonWithText,
  ButtonWithIcon,
  ButtonWithTextAndIcon
} from "gecco/handlebars";
```

These examples are proposed public API shapes, not permission to ignore the existing package structure.

Inspect the current package exports and naming conventions before deciding the final API.

The three compositions must derive from one canonical specification and shared semantics.

---

## 9. DESIGN TOKEN INTEGRATION

GECCO's existing DTCG token foundation remains the source of truth.

Extend the existing token architecture rather than introducing a parallel one.

### 9.1 Token requirements

Components must reference semantic design tokens for applicable values, including:

- Color.
- Typography.
- Spacing.
- Sizing.
- Border radius.
- Border width.
- Shadows.
- Focus indicators.
- Motion.
- Component-specific semantic values.

Use the existing token taxonomy and transformation conventions where possible.

### 9.2 Token resolution

The compiler must be able to:

- Resolve token references.
- Detect missing references.
- Detect invalid token types.
- Respect token aliases.
- Resolve theme and mode variants.
- Preserve semantic meaning.
- Generate appropriate CSS custom properties.
- Produce diagnostics for unsupported or unresolved values.

### 9.3 Theme and CSS architecture

Evaluate how existing GECCO token outputs can support:

- Multiple themes.
- Light and dark modes.
- Contextual themes.
- Component-scoped styles.
- Native CSS cascade layers.
- Scoped CSS.

The compiler must not generate global styles that unexpectedly override application styles.

The token system and generated CSS must have a predictable cascade strategy.

---

## 10. AI-AGENT INTEROPERABILITY

AI-agent interoperability must be intrinsic to the component specification.

It must not be treated as a future add-on.

GECCO should make its components discoverable, understandable, validatable, composable, and instantiable by AI agents.

An agent must not need to reverse-engineer component behavior from generated JSX, HTML, or CSS.

### 10.1 Agent-readable component contracts

Each component should expose machine-readable information about:

- Component identity.
- Description and purpose.
- Properties.
- Types and constraints.
- Required and optional values.
- Defaults.
- Available states.
- Supported actions.
- Emitted events.
- Accessibility requirements.
- Slots.
- Composition rules.
- Token references.
- Target compatibility.
- Unsupported capabilities.
- Instantiation constraints.

### 10.2 Agent-safe instantiation

AI agents must instantiate components through validated contracts.

Requirements:

- Approved component catalog.
- Explicit property validation.
- Allowed values and constraints.
- Valid composition rules.
- Explicit action permissions.
- Safe event handling.
- Runtime validation where appropriate.
- Safe serialization.
- No arbitrary executable code.
- No bypass of accessibility constraints.
- No uncontrolled injection of CSS or scripts.

An agent may select and configure permitted components, but it must not bypass GECCO's component contracts.

### 10.3 Component catalog

Evaluate a machine-readable component catalog that supports:

- Component discovery.
- Search and filtering.
- Component metadata.
- Version information.
- Property schemas.
- Composition information.
- Supported targets.
- Agent capability descriptions.
- Compatibility information.

The catalog must be derived from canonical component specifications rather than maintained independently.

---

## 11. PROTOCOL INTEROPERABILITY

Investigate and integrate relevant agent and UI interoperability protocols through explicit adapters.

Do not make an external protocol the canonical GECCO architecture.

GECCO owns its component specification and maps that specification to external protocols.

### 11.1 A2UI — Agent-to-User Interface

Treat A2UI as a primary interoperability target for declarative agent-generated interfaces.

Investigate the current authoritative A2UI specification and determine how GECCO can support:

- Component catalogs.
- Component schemas.
- Declarative UI trees.
- Data bindings.
- Actions and events.
- Incremental UI updates.
- Renderer capabilities.
- Component instantiation.
- Validation and compatibility.

Build an A2UI adapter or integration layer where justified by the existing architecture.

Define explicit mappings between GECCO component concepts and A2UI concepts.

Do not claim that every GECCO capability has a direct A2UI equivalent.

Document:

- Supported mappings.
- Unsupported capabilities.
- Required extensions.
- Lossy transformations.
- Runtime assumptions.
- Compatibility limitations.

### 11.2 AG-UI

Treat AG-UI as a complementary agent-application communication protocol.

Investigate its role in:

- Agent-to-application communication.
- Event streaming.
- Shared state.
- Tool execution.
- UI updates.
- Human-in-the-loop workflows.

Do not conflate AG-UI with the canonical component specification or component rendering system.

Define how AG-UI may communicate with GECCO-generated interfaces and component actions.

### 11.3 WebMCP

Investigate WebMCP and its suitability for exposing structured, discoverable capabilities to AI agents.

Distinguish clearly between:

- Component definition.
- Component rendering.
- Component interaction.
- Agent actions.
- Tool or capability exposure.
- Agent-application communication.

Do not assume that WebMCP replaces GECCO's component model or compiler.

### 11.4 Protocol research requirements

Use authoritative and current protocol specifications and documentation.

For each protocol:

1. Establish its actual purpose.
2. Identify supported concepts.
3. Identify relevant schemas and message types.
4. Determine integration requirements.
5. Identify gaps between GECCO and the protocol.
6. Propose a minimal adapter boundary.
7. Document version and compatibility considerations.

Never invent protocol capabilities or claim compliance without evidence.

---

## 12. MULTI-TARGET OUTPUT AND DISTRIBUTION

GECCO must be able to compile the same canonical component into multiple targets.

Initial priorities:

- React.
- Handlebars.

Future possibilities:

- Vue.
- Web Components.
- Static HTML/CSS.
- A2UI-compatible declarative output.

### 12.1 Target consistency

Every backend must preserve the canonical component's:

- Identity.
- Semantics.
- Properties.
- Interaction contract.
- Accessibility requirements.
- Composition rules.
- Token references.
- Supported states.

A target adapter must not redefine these semantics.

### 12.2 Target capability model

Define a capability model that makes it possible to determine whether a target supports a particular component feature.

For example:

- Supported.
- Partially supported.
- Unsupported.
- Supported with a documented fallback.

The compiler must report incompatibilities rather than silently dropping functionality.

### 12.3 Distribution

Evaluate how compiled artifacts should be packaged and distributed through the existing GECCO package structure.

Consider:

- Independent component imports.
- Target-specific entry points.
- Tree-shaking.
- Versioning.
- Dependency management.
- Type declarations.
- Generated CSS.
- Component metadata.
- Documentation artifacts.

Do not prescribe a new package layout until the existing package structure has been inspected.

---

## 13. TESTING AND QUALITY REQUIREMENTS

Testing must validate the canonical specification and the complete compilation workflow.

### 13.1 Specification tests

Test:

- Valid specifications.
- Invalid specifications.
- Missing required fields.
- Invalid property types.
- Invalid values.
- Invalid token references.
- Invalid compositions.
- Accessibility violations.
- Unsupported target features.
- Version compatibility.

### 13.2 Domain tests

Test domain invariants and business rules independently of rendering frameworks.

### 13.3 Compiler tests

Test:

- Parsing.
- Validation.
- Resolution.
- Normalization.
- IR generation, if present.
- Backend transformations.
- Deterministic output.
- Diagnostics.
- Error handling.

### 13.4 Cross-target tests

Compile the same Button specification to React and Handlebars.

Verify that both outputs preserve the same canonical semantics and constraints.

### 13.5 Accessibility tests

Validate generated components against their declared accessibility contracts.

Include automated tests where possible and document checks requiring runtime or human verification.

### 13.6 Regression tests

Preserve existing behavior.

Add regression tests before changing established interfaces or compiler behavior.

Do not remove existing tests simply to make an implementation pass.

---

## 14. DOCUMENTATION REQUIREMENTS

Evolve existing documentation.

The documentation must explain the actual architecture and implementation, not an aspirational architecture disconnected from the repository.

Audit and update:

- `.github/agent-context/components/README.md`
- `.github/agent-context/components/SPECIFICATION.md`
- `.github/agent-context/components/ARCHITECTURE.md`
- `.github/agent-context/components/TOKEN_SYSTEM.md`

Document:

1. The five conceptual UI component layers.
2. The existing DDD architecture and relevant bounded contexts.
3. The existing Hexagonal Architecture and port/adapter boundaries.
4. The canonical component specification.
5. The relationship between specification and IR.
6. The compilation pipeline.
7. Token resolution and CSS generation.
8. Backend architecture.
9. Component composition.
10. AI-agent interoperability.
11. A2UI, AG-UI, and WebMCP integration boundaries.
12. Versioning and compatibility.
13. Testing and validation.
14. Button implementation as the reference example.

Avoid duplicating documentation across files.

Use cross-references to establish clear ownership of concepts.

---

## 15. IMPLEMENTATION STRATEGY

Work incrementally.

Do not attempt a wholesale rewrite.

### Phase 1 — Repository and architecture discovery

Before changing code:

1. Read all relevant instructions under `.github`.
2. Inspect the repository structure.
3. Read the existing component documentation.
4. Inspect `packages/gecco-spec`.
5. Inspect `packages/gecco-engine`.
6. Inspect the component application.
7. Inspect `packages/gecco-adapter-react`.
8. Inspect `packages/gecco-tokens`.
9. Inspect relevant schemas and tests.
10. Trace the actual specification-to-output workflow.
11. Identify existing IR, if any.
12. Map the existing DDD and Hexagonal Architecture.

Deliver an architecture audit containing:

- Existing capabilities.
- Existing domain boundaries.
- Existing ports and adapters.
- Existing specifications and schemas.
- Existing compiler stages.
- Existing token pipeline.
- Existing React implementation.
- Existing tests.
- Architectural gaps.
- Duplicated or overlapping abstractions.
- Recommended minimal changes.

Do not implement architectural changes before this audit is complete.

### Phase 2 — Architecture and specification design

Based on the audit:

1. Define the canonical component specification.
2. Define the five component-layer responsibilities.
3. Map the specification to existing DDD concepts.
4. Map compiler stages to existing implementation.
5. Determine whether the existing IR is sufficient.
6. Define target capability handling.
7. Define AI-agent capability metadata.
8. Define protocol adapter boundaries.
9. Define versioning and compatibility.
10. Update the existing architecture documentation.

Present the proposed changes and their rationale before making substantial structural modifications.

### Phase 3 — Button reference implementation

Implement the Button specification and the three required compositions:

- `ButtonWithText`
- `ButtonWithIcon`
- `ButtonWithTextAndIcon`

Validate the complete workflow:

Canonical specification → validation → resolution/normalization → IR if required → React backend → Handlebars backend.

Ensure that both backends derive from the same canonical semantics.

### Phase 4 — Agent interoperability

Add the machine-readable component catalog and agent capability information.

Evaluate and implement the required A2UI integration.

Investigate AG-UI and WebMCP integration without conflating their responsibilities.

### Phase 5 — Generalization

Once the Button workflow is proven:

1. Generalize the specification model.
2. Generalize validation and composition.
3. Generalize target compilation.
4. Improve documentation generation.
5. Add additional component families incrementally.
6. Extend protocol support according to demonstrated requirements.

Do not generalize abstractions prematurely.

---

## 16. ENGINEERING RULES

Follow these rules throughout the work.

### Architecture

- Preserve the existing DDD and Hexagonal Architecture.
- Do not create a parallel architecture.
- Do not introduce unnecessary crates or packages.
- Do not duplicate the token system.
- Do not duplicate existing compiler abstractions.
- Keep domain logic independent of rendering frameworks.
- Keep protocol integrations behind explicit boundaries.
- Prefer extending existing abstractions over introducing replacements.

### Specification

- The canonical specification is the source of truth.
- The specification must be machine-readable and versioned.
- Validation must be deterministic.
- Accessibility requirements must be enforceable.
- Agent capabilities must be explicit.
- Component contracts must not be inferred from generated code.

### Compiler

- Use the same canonical semantics across backends.
- Do not allow backend-specific interpretations to become authoritative.
- Preserve deterministic output.
- Report unsupported capabilities.
- Keep the IR derived and normalized, not independently maintained.

### Tokens and CSS

- Reuse the existing DTCG foundation.
- Do not hardcode design-system values unnecessarily.
- Do not create global styling side effects.
- Keep overrides scoped.
- Preserve token provenance and semantic meaning.

### AI safety

- Do not permit arbitrary executable code through component specifications.
- Validate agent-provided properties.
- Restrict actions to explicitly permitted capabilities.
- Preserve accessibility constraints.
- Validate composition and serialization.
- Never allow agents to bypass the canonical contract.

### Code quality

- Follow existing Rust and TypeScript conventions.
- Keep changes focused and reviewable.
- Add tests for new behavior.
- Preserve regression coverage.
- Update documentation alongside implementation.
- Avoid speculative abstractions.
- Avoid unrelated refactoring.
- Explain breaking changes before introducing them.

---

## 17. REQUIRED DELIVERABLES

The work should ultimately produce the following outcomes, integrated into the existing repository.

### A. Architecture audit

A clear account of what GECCO already implements, what is missing, and what should be extended.

### B. Canonical Component Specification

A versioned, machine-readable, framework-independent source of truth for component definitions.

### C. Component validation

Schema, type, semantic, token, composition, accessibility, and target validation.

### D. Compiler integration

A specification-driven compilation pipeline using the existing compiler architecture and an appropriate canonical IR where required.

### E. Button reference implementation

Three independently importable compositions:

- `ButtonWithText`
- `ButtonWithIcon`
- `ButtonWithTextAndIcon`

### F. Multiple rendering targets

React and Handlebars generated from the same canonical component semantics.

### G. AI-agent interoperability

Machine-readable component catalog, agent-safe instantiation, capability metadata, and an explicit A2UI integration strategy.

### H. Protocol integration assessment

A technically grounded assessment and integration boundaries for A2UI, AG-UI, and WebMCP.

### I. Tests

Specification, domain, compiler, cross-target, accessibility, and regression tests.

### J. Documentation

Updated existing architecture, specification, and token documentation.

---

## 18. DEFINITION OF DONE

The architecture is successful when:

1. GECCO has one authoritative, versioned component specification.
2. Component definitions can be validated without rendering them.
3. Component behavior and accessibility are explicitly defined.
4. The existing DTCG token system remains the visual source of truth.
5. The existing DDD and Hexagonal Architecture are preserved and extended appropriately.
6. A canonical IR exists only where it provides a genuine compiler benefit.
7. React and Handlebars compile from the same canonical semantics.
8. The three Button compositions can be imported independently.
9. Icon-only Button accessibility requirements are enforced.
10. Target limitations are explicit and diagnosable.
11. Components are discoverable and understandable by AI agents.
12. Agent instantiation is constrained by machine-readable contracts.
13. A2UI integration is based on documented protocol capabilities.
14. AG-UI and WebMCP are treated according to their actual responsibilities.
15. Existing functionality and tests remain intact.
16. Documentation describes the real implementation.
17. New abstractions have clear ownership and do not duplicate existing capabilities.

---

## 19. FIRST ACTION — DO NOT SKIP

Begin with **Phase 1: Repository and Architecture Discovery**.

Do not start by creating files, packages, schemas, compiler stages, or a new architecture.

First inspect the actual repository and report:

1. What already exists.
2. How the existing specification is represented.
3. How the existing Rust DDD and Hexagonal Architecture work.
4. How the current compiler pipeline works.
5. Whether an IR already exists.
6. How DTCG tokens flow into CSS.
7. How the React adapter currently works.
8. What is missing for Handlebars.
9. What is missing for AI-agent interoperability.
10. Which existing files and modules should be extended.
11. Which new abstractions, if any, are genuinely necessary.
12. The smallest coherent implementation plan.

For every architectural recommendation, identify the existing code or documentation that supports the recommendation.

Clearly distinguish:

- Existing functionality.
- Proposed changes.
- New functionality.
- Unresolved questions.
- Assumptions requiring verification.

Do not claim that something exists until you have inspected its implementation.

Do not claim that something is missing until you have searched for it.

**The goal is not to make GECCO conform to a newly invented architecture. The goal is to evolve GECCO into a specification-driven, multi-target, agent-compatible component compiler by building on the architecture and capabilities it already has.**

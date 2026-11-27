# GECCO Design Token System

## 1. Overview
The **Design Token System** is the centralized repository of all visual design values (colors, typography, spacing, etc.) used by GECCO components. 

In the GECCO architecture, tokens are treated as **first-class data**. The Component Specification does not define values; it defines *relationships* to these tokens.

## 2. The Core Principle: Separation of Intent and Value

The power of the GECCO architecture lies in this separation:
- **Component Specification (Intent):** "I need a color from the `brand.main` token."
- **Design Token System (Value):** "`brand.main` is `#007bff`."

This allows the same component specification to be styled in infinitely many ways by simply changing the token values, without ever touching the component's code or specification.

---

## 3. Token Structure and Hierarchy

Tokens are organized into a structured, namespace-driven hierarchy to ensure clarity and prevent collisions.

### A. Namespace Structure
Tokens follow a logical path: `{namespace}.{category}.{sub-category}.{level/role}`

**Example:** `colors.brand.primary` or `spacing.scale.large`.

### B. The Three Layers of Tokens

To manage complexity, we use a layered approach to token definitions:

1.  **Global/Primitive Tokens (The Base):**
    - These are the raw, unsemantic values of the design system.
    - They represent fixed colors (e.g., `blue-500`), spacing increments, etc.
    - They should *not* be used directly in components.

2.  **Alias/Semantic Tokens (The Meaning):**
    - These tokens map the primitive values to a specific *intent*.
    - They give names to roles (e.g., `color.action.primary` maps to `blue-500`).
    - This is the layer that components should reference.

3.  **Component-Specific Tokens (The Extension):**
    - These are specialized tokens used only by specific component types to handle fine-grained adjustments (e.g., `button.padding.small`).
    - They act as an override layer for specific components while still using the semantic foundation.

---

## 4. Interaction with the Component Specification

The relationship between the `SPECIFICATION` and the `TOKEN_SYSTEM` is defined by **Path-Based Referencing**.

### The Mechanism:
When the GECCO Engine processes a component specification, it identifies all token references (e.g., `{tokens.colors.brand.main}`). It then performs the following:

1.  **Lookup:** The engine looks up the value in the current `TokenRegistry`.
2.  **Resolution:** It resolves the path to a concrete value (e.g., `#007bff`).
3.  **Injection:** The resolved value is injected into the component's internal representation (the IR) before being passed to the Target Adapters.

### Example:
**In `button.spec.yaml`:**
`apply: "{tokens.colors.brand.main}"`

**In the `TokenRegistry`:**
`colors: { brand: { main: "#007bff" } }`

**Result in the React Adapter:**
The generated CSS/Inline-style will use `#007bff`.

---

## 5. The Role of the Engine (The Resolver)

The **GECCO Engine** is responsible for managing the token-to-component mapping. It performs:

- **Namespace Validation:** Ensuring that all token paths used in a specification exist in the provided `TokenRegistry`.
- **Resolution of Responsive/Contextual Tokens:** Handling tokens that change based on viewport or theme (e.g., `{tokens.colors.text.on-dark}`).
- **Constraint Checking:** Ensuring that token values adhere to any constraints defined in the specification (e.g., "color must be a valid hex code").

---
*This document is part of the GECCO Components initiative documentation.*

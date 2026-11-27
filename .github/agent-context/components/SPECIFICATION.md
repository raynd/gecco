# GECCO Component Specification (Draft v1)

## 1. Overview
The GECCO Component Specification is a technology-independent, declarative model that describes the "what" and the "how" of a user interface component. It is designed to be both human-readable (for developers) and machine-actionable (for AI agents/generators).

The specification is structured into several key areas:
- **Identity:** The unique name and version of the component.
- **Contract:** The input properties (props) and output events (emits).
- **Archetype:** The semantic role and behavioral model.
- **Behavior:** State management, transitions, and constraints.
- **Appearance:** The mapping of properties to design tokens.
- **A11y:** Accessibility requirements and ARIA mappings.
- **Composition:** How the component can be composed with other elements or slots.

---

## 2. The Core Model: Intent-Based Specification

The specification does not describe *how to code* a component in React or Vue. Instead, it describes the **intent** of the component. 

### A. The Contract (Input & Output)
The contract defines the external interface of the component.

- **Properties (`properties`):** The inputs that can be passed to the component (e.g., `label`, `size`, `variant`).
- **Events (`events`):** The outputs that the component emits (e.g., `onPress`, `onChange`).

### B. The Archetype (The "What")
The archetype defines the component's fundamental role in the DOM and the user interface.

- **Role:** The semantic HTML role (e.g., `button`, `checkbox`, `input`).
- **Interaction Model:** The primary way the component is interacted with (e.g., `click-or-tap`).

### C. The Behavior (The "How")
Behavior defines the internal state machine and how that state is triggered.

- **States:** A set of possible conditions the component can be in (e.g., `default`, `hover`, `loading`, `disabled`).
- **Transitions:** The rules for moving between states based on property changes or user interactions.
- **Constraints:** Logical rules that prevent invalid combinations of states (e.g., "a component cannot be both `loading` and `disabled`").

### D. The Appearance (The "Visual")
Appearance defines how the component's properties and states map to the **Design Token System**.

- **Mapping Rules:** Declarative rules that associate specific property values or states with design tokens (e.g., `when: "variant == primary" -> apply: "{tokens.colors.brand.main}"`).
- **Strategy:** The strategy for how own visual properties are applied (e.g., `variant_based`, `property_based`).

### E. Accessibility (The "A11y")
Accessibility is a first-class citizen in the specification.

- **ARIA Mappings:** The rules for mapping properties to ARIA attributes (e.g., `label` maps to `aria-label`).
- **Focus Management:** Rules for how the component handles focus and keyboard interactions.

### F. Composition (The "Structure")
Composition defines how the component handles internal layout and content injection.

- **Slots:** Named areas within the component where external content can be placed (e.g., an icon slot, a text slot).
- **Composition Rules:** Constraints on how the component can be composed with other components.

---

## 3. Reference Case: The Button

The **Button** serves as our primary test case for the specification.

### 1. Identity
- **ID:** `gecco/button`
- **Name:** `Button`

### 2. Contract
| Property | Type | Description | Default | Required |
| :--- | :--- | :--- | :--- | :--- |
| `label` | `string` | The text content of the button. | - | Yes |
| `variant` | `enum` | The visual style (primary, secondary, etc.). | `primary` | No |
| `size` | `enum` | The size of the button (small, medium, large). | `medium` | No |
| `isDisabled` | `boolean` | Whether the button is disabled. | `false` | No |
| `isLoading` | `boolean` | Whether the button is in a loading state. | `false` | No |
| `type` | `enum` | The HTML button type (button, submit, reset). | `button` | No |
| `icon` | `object` | An optional icon identifier. | - | No |

**Events:**
- `onPress`: Triggered on click or tap.

### 3. Archetype
- **Role:** `button`
- **Interaction Model:** `click-or-tap`

### 4. Behavior
**States:**
| State | Trigger |
| :--- | :--- |
| `default` | Initial state. |
| `hover` | `pointer_enter` |
| `active` | `pointer_down` |
| `focus` | `focus` |
| `disabled` | `isDisabled == true` |
| `loading` | `isLoading == true` |

**Constraints:**
- `[loading, disabled]` are mutually exclusive.

### 5. Appearance (Mapping to Tokens)
| When | Apply |
| :--- | :--- |
| `variant == primary` | `{tokens.colors.brand.main}` (Background), `{tokens.colors.brand.on-main}` (Text) |
| `variant == secondary` | `{tokens.colors.neutral.subtle}` (Background), `{tokens.colors.neutral.on-subtle}` (Text) |
| `size == small` | `{tokens.spacing.scale.small}` (Padding), `{tokens.typography.scale.small}` (Font) |

### 6. Accessibility
- **ARIA:** If `label` is empty and `icon` is present, `icon` becomes the `aria-label`.
- **Role:** Uses native `<button>` element.

### 7. Composition
| Slot | Position | Description |
| :--- | :--- | :--- |
| `icon_start` | `leading` | Leading icon placement. |
| `content` | `center` | The primary text/label content. |
| `icon_end` | `trailing` | Trailing icon placement. |

---
*This document is part of the GECCO Components initiative documentation.*

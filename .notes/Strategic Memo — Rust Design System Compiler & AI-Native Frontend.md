# Strategic Memo: Rust Design System Compiler & AI-Native Frontend

## 1. Ausgangspunkt

Aktuell entsteht ein Rust CLI Tool für unsere Merkle-/Dentsu-Projekte.

Die erste Aufgabe:

**Figma Design Tokens → technische Artefakte**

Zum Beispiel:

- CSS Custom Properties
- CSS-in-JS
- TypeScript/JavaScript
- JSON
- weitere Framework-spezifische Outputs

Ziel ist zunächst ein **Design-System-Accelerator**, der die Übersetzung von Figma Design Variables und Tokens in produktionsfähigen Frontend-Code automatisiert.

Langfristig sollte das Tool jedoch nicht als reiner **Figma → CSS Converter** gedacht werden.

Die interessantere Perspektive ist:

> **Ein Design-System-Compiler, der ein semantisches Designmodell erzeugt und daraus verschiedene technische und AI-relevante Artefakte generiert.**

---

# 2. Die zentrale Zukunftsthese

Die Frontend-Welt entwickelt sich von:

> Design → Components → UI → Human

in Richtung:

> Design → Semantik → UI + Capabilities → Human + Agent

Heute optimieren wir Component Libraries primär für Menschen und Entwickler.

Beispiele:

- Radix
- shadcn/ui
- Zag.js
- MUI
- Headless UI
- etc.

Die nächste Generation muss zusätzlich für **AI Agents** verständlich und nutzbar sein.

Dabei geht es nicht darum, dass eine KI Pixel „sieht“.

Sie sollte ein strukturiertes Modell verstehen:

```text
System
 ├── UI
 │    ├── Components
 │    ├── States
 │    └── Layout
 │
 └── Capabilities
      ├── Search
      ├── Filter
      ├── Edit
      ├── Submit
      ├── Confirm
      └── Navigate
```

---

# 3. Der Browser wird zur Agent Runtime

Eine wichtige Entwicklung ist die zunehmende Integration von AI- und Agent-Funktionen in den Browser.

Ein wichtiger Schritt ist beispielsweise WebMCP: Web-Anwendungen können strukturierte Tools mit Namen, Beschreibung und Input-Schema für Agents bereitstellen.

Damit muss ein Agent nicht zwingend eine Website wie ein Mensch bedienen:

```text
DOM
 ↓
find button
 ↓
click
 ↓
wait
 ↓
read page
```

sondern kann mit einer Capability arbeiten:

```text
searchProducts({
  category: "running shoes",
  size: 44
})
```

Das ist ein fundamentaler Unterschied.

Die UI bleibt für Menschen wichtig.

Aber zusätzlich entsteht eine **maschinenlesbare Capability-Schicht**.

---

# 4. Component Libraries könnten sich dadurch verändern

Heute denken wir in Komponenten:

```text
Button
Input
Select
Dialog
Tabs
Card
Tooltip
Table
```

Für Agents ist eine andere Abstraktion möglicherweise sinnvoller:

```text
Action
Choice
Input
Confirmation
Navigation
Search
Filter
Data
Status
Progress
Error
```

Eine Komponente beschreibt also zunehmend nicht nur:

> Wie sieht etwas aus?

sondern auch:

> Was kann damit gemacht werden?

Beispiel:

```text
Button
 ├── visual role: primary
 ├── semantic role: action
 ├── state: default / hover / disabled / loading
 ├── accessibility
 └── capability: submit
```

Damit wird eine Component Library zu einem **UI + Capability System**.

---

# 5. Das Rust Tool sollte deshalb nicht CSS als internes Modell verwenden

Das ist vermutlich eine der wichtigsten Architekturentscheidungen.

Nicht:

```text
Figma
 ↓
CSS
 ↓
fertig
```

Sondern:

```text
Figma
 ↓
Parser
 ↓
Normalized Design Model
 ↓
Compiler
 ↓
CSS / TS / React / JSON / etc.
```

CSS ist nur ein Output.

Das interne Modell sollte unabhängig vom Ziel-Framework sein.

---

# 6. Design Model / Intermediate Representation

Das Rust Tool sollte langfristig eine eigene **Intermediate Representation (IR)** besitzen.

Beispielsweise:

```text
Design Model
 ├── Tokens
 ├── Collections
 ├── Modes
 ├── Themes
 ├── Semantics
 ├── Components
 ├── States
 ├── Relationships
 └── Capabilities
```

Dadurch kann später aus demselben Modell erzeugt werden:

```text
                    Design Model
                         │
          ┌──────────────┼──────────────┐
          ▼              ▼              ▼
         CSS          TypeScript       JSON
          │              │              │
          ▼              ▼              ▼
       Frontend      Components       AI/Agent
                                        │
                                        ▼
                                  UI Contracts
```

---

# 7. Tokens sollten semantisch werden

Ein einfacher Token:

```json
{
  "color-blue-600": "#2563eb"
}
```

enthält primär visuelle Information.

Interessanter für Menschen **und Agents** wäre:

```json
{
  "name": "action.primary",
  "type": "color",
  "value": "{color.blue.600}",
  "semanticRole": "primary-action",
  "usage": ["button", "link", "cta"]
}
```

Der Unterschied:

```text
blue-600
```

ist ein visueller Wert.

```text
primary-action
```

ist semantisches Wissen.

Diese Semantik kann später von AI-Systemen genutzt werden.

---

# 8. Die bestehende Token-Struktur ist bereits ein guter Ausgangspunkt

Eine gute Design-System-Hierarchie könnte beispielsweise so aussehen:

```text
Color Primitives
      ↓
Color Semantic
      ↓
Button Intent
      ↓
Button State
```

Das ist bereits mehr als eine Sammlung von CSS Variablen.

Es ist ein **semantisches Modell**.

Beispiel:

```text
blue-600
   ↓
primary
   ↓
button-primary
   ↓
button-primary-hover
```

Diese Beziehungen sollten im internen Modell erhalten bleiben.

Nicht einfach alles zu flachen CSS Variablen reduzieren.

---

# 9. States sollten First-Class Concepts sein

Ein Component ist nicht nur:

```text
Button
```

sondern:

```text
Button
 ├── default
 ├── hover
 ├── active
 ├── focus
 ├── disabled
 ├── loading
 ├── error
 └── success
```

Langfristig könnte zusätzlich eine Agent-Ebene existieren:

```text
Button
 ├── Human interaction
 │    ├── pointer
 │    ├── keyboard
 │    └── touch
 │
 └── Agent interaction
      ├── available
      ├── requires-confirmation
      ├── executing
      ├── completed
      └── failed
```

Damit kann das Design System nicht nur visuelle Zustände beschreiben, sondern auch **Interaktionszustände**.

---

# 10. UI und Capability sollten getrennt werden

Eine wichtige Architekturidee:

```text
                 Application
                      │
            ┌─────────┴─────────┐
            ▼                   ▼
           UI              Capabilities
            │                   │
       Human UX             Agent UX
```

Beispiel:

```text
Capability:
    searchOrders()

Human UI:
    SearchInput
    Filter
    Button
    Table

Agent:
    searchOrders({
      customer: "...",
      status: "open"
    })
```

Beide greifen auf dieselbe fachliche Capability zu.

Die UI ist damit nicht mehr zwingend die einzige Möglichkeit, eine Funktion auszuführen.

---

# 11. Das führt zu einem neuen Design-System-Modell

Ein zukünftiges Design System könnte vier Ebenen haben:

```text
┌──────────────────────────────────────────┐
│                 BRAND                    │
│                                          │
│ colors / typography / spacing / radius   │
└────────────────────┬─────────────────────┘
                     │
┌────────────────────▼─────────────────────┐
│              PRIMITIVES                  │
│                                          │
│ box / stack / grid / text / icon         │
└────────────────────┬─────────────────────┘
                     │
┌────────────────────▼─────────────────────┐
│             COMPONENTS                   │
│                                          │
│ button / input / dialog / table          │
└────────────────────┬─────────────────────┘
                     │
┌────────────────────▼─────────────────────┐
│            CAPABILITIES                  │
│                                          │
│ search / edit / submit / confirm         │
│ filter / navigate / purchase             │
└──────────────────────────────────────────┘
```

Das Design System wird dadurch von einer **Component Library** zu einer **UI Capability Platform**.

---

# 12. Generative UI: Nicht alles muss dynamisch sein

Die Zukunft muss nicht bedeuten:

> AI generiert jede UI komplett neu.

Das wäre problematisch für:

- Accessibility
- Performance
- Security
- Brand Consistency
- UX Consistency
- Testing
- Compliance

Wahrscheinlicher ist ein hybrides Modell:

```text
                 Design System
                      │
                      ▼
                Constraints
                      │
             ┌────────┴────────┐
             ▼                 ▼
           Human             Agent
             │                 │
             └────────┬────────┘
                      ▼
                  UI Runtime
```

Die **Constraints sind deterministisch**.

Die **Komposition kann dynamisch sein**.

Beispiel:

> „Zeige mir die drei relevanten Kampagnen für meinen Termin morgen und gib mir die Möglichkeit, eine davon zu bearbeiten.“

Die AI könnte aus vorhandenen Bausteinen dynamisch zusammensetzen:

```text
CampaignCard
CampaignCard
CampaignCard

+
DateFilter

+
EditAction
```

Die AI erfindet dabei nicht beliebiges HTML/CSS.

Sie komponiert aus einem kontrollierten UI-System.

---

# 13. MCP Apps und WebMCP sind relevante Signale

Die Entwicklung von MCP und WebMCP zeigt eine wichtige Richtung:

**Tools und UI beginnen zusammenzuwachsen.**

Ein Agent kann eine Capability aufrufen und dabei eine passende interaktive UI erhalten.

Damit verschiebt sich die Frage von:

> „Welche Seite soll der Agent öffnen?“

zu:

> „Welche Capability soll der Agent ausführen und welche UI ist dafür sinnvoll?“

Das ist für Design Systems hochinteressant.

---

# 14. Der eigentliche langfristige Wert des Rust Tools

Heute:

```text
Figma → CSS
```

Morgen:

```text
Figma
 ↓
Design Model
 ↓
CSS
 ↓
Components
 ↓
UI Contracts
 ↓
Agent Capabilities
```

Übermorgen:

```text
Figma / Design System
          ↓
   Design System IR
          ↓
      Compiler
          ↓
 ┌────────┼─────────┐
 ▼        ▼         ▼
CSS      UI       Agent
         Runtime  Runtime
```

Das Tool wäre dann kein Token Converter mehr.

Es wäre ein **Design-System-Compiler**.

---

# 15. Mögliche Zielarchitektur

```text
                         Figma
                           │
                           ▼
                  ┌─────────────────┐
                  │     Parser      │
                  └────────┬────────┘
                           │
                           ▼
              ┌────────────────────────┐
              │    Design System IR    │
              │                        │
              │ Tokens                 │
              │ Semantics              │
              │ Themes                 │
              │ Modes                  │
              │ Components             │
              │ States                 │
              │ Capabilities           │
              └───────────┬────────────┘
                          │
                    ┌─────┴─────┐
                    ▼           ▼
                Compiler      Validator
                    │
        ┌───────────┼───────────────┐
        ▼           ▼               ▼
       CSS         TS/JS          JSON
        │           │               │
        ▼           ▼               ▼
    Frontend    Components      AI/Agents
                                    │
                                    ▼
                              UI Contracts
```

---

# 16. AI sollte den Code analysieren können

Langfristig könnte Qwen oder ein anderer Coding Agent auf die Codebase zugreifen:

```text
Repository
   │
   ├── source code
   ├── README
   ├── ADRs
   ├── design tokens
   ├── component definitions
   └── architecture
          │
          ▼
        Qwen
          │
          ▼
   Design System Model
```

Der Agent könnte beispielsweise feststellen:

```text
AuthService
   ↓
IdentityProvider
```

und daraus automatisch Änderungen am Architekturmodell vorschlagen.

Das gleiche Prinzip kann auf UI angewendet werden.

---

# 17. Eine mögliche langfristige Vision

Das Tool könnte irgendwann folgende Pipeline anbieten:

```bash
design-system import figma
design-system validate
design-system compile css
design-system compile react
design-system compile web-components
design-system compile agent-schema
design-system docs
design-system architecture
```

Dabei ist alles aus demselben Modell abgeleitet.

Das wäre wesentlich mächtiger als ein klassischer Figma Exporter.

---

# 18. Strategische Positionierung

Für die eigene Karriere ist diese Richtung interessant, weil sie mehrere Bereiche verbindet:

```text
Frontend Engineering
        +
Design Systems
        +
Developer Tooling
        +
Rust
        +
Compiler / IR Design
        +
AI Agents
        +
Web Platform
```

Damit bewegt sich das Projekt weg von:

> „Ich baue noch eine Component Library.“

und hin zu:

> **„Ich entwickle Infrastruktur für AI-native Design Systems.“**

Das ist eine deutlich eigenständigere technische Positionierung.

---

# 19. Was jetzt gebaut werden sollte

Nicht versuchen, sofort die komplette AI-native Zukunft umzusetzen.

Stattdessen die Architektur heute so wählen, dass sie diese Zukunft ermöglicht.

### Phase 1 — Foundation

```text
Figma Variables
       ↓
Normalized Design Model
       ↓
CSS
```

Fokus:

- robuste Figma API Integration
- Token Collections
- Modes
- Aliases
- References
- Themes
- responsive values
- Naming
- Validation

### Phase 2 — Semantics

```text
Design Model
       ↓
Semantic Model
```

Einführen von:

- primitive tokens
- semantic tokens
- roles
- intents
- states
- relationships

### Phase 3 — Components

```text
Semantic Model
       ↓
Component Model
```

Zum Beispiel:

```text
Button
 ├── anatomy
 ├── variants
 ├── states
 ├── tokens
 ├── accessibility
 └── interactions
```

### Phase 4 — Agent Layer

```text
Component Model
       ↓
Capability Model
       ↓
Agent Schema
```

Beispielsweise:

```text
action
input
choice
confirmation
search
filter
navigation
```

### Phase 5 — Runtime

```text
Design System
       ↓
UI Runtime
       +
Agent Runtime
```

Damit kann die AI UI dynamisch aus kontrollierten Bausteinen zusammensetzen.

---

# 20. Die wichtigste Architekturentscheidung

Das Projekt sollte **nicht** mit der Frage starten:

> „Wie generieren wir möglichst schnell CSS?“

Sondern:

> **„Welches semantische Modell brauchen wir, damit CSS heute nur ein Output ist und AI/Agent UI morgen ebenfalls ein Output sein kann?“**

Wenn diese Entscheidung richtig getroffen wird, bleibt das Projekt offen für:

```text
CSS
CSS-in-JS
React
Web Components
Native Web Components
Tailwind
JSON
TypeScript
MCP
WebMCP
Agent UI
Generative UI
Documentation
Architecture
```

---

# 21. Leitgedanke

Die vielleicht wichtigste These für das Projekt:

> **Das Frontend der Zukunft wird nicht ausschließlich aus statisch entwickelten Screens bestehen. Es wird aus einem kontrollierten System aus Design, Semantik, Components und Capabilities bestehen, aus dem sowohl Menschen als auch AI Agents ihre Interfaces beziehen können.**

Daraus folgt:

> **Das Design System wird nicht nur bestimmen, wie die UI aussieht. Es wird beschreiben, was die UI bedeutet, welche Zustände existieren und welche Aktionen möglich sind.**

Und genau dort kann das Rust Tool langfristig ansetzen.

**Heute:**  
Figma → CSS

**Morgen:**  
Figma → Design Model → Components

**Übermorgen:**  
Design Model → Human UI + Agent UI + Capabilities

Das Ziel wäre damit nicht, die nächste Component Library zu bauen.

Das Ziel wäre, einen **Compiler für AI-native Design Systems** zu bauen.

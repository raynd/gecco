# Documentation & Architecture Strategy

## 1. Ausgangslage

Das Projekt besteht aus einem komplexen Rust CLI / Tooling-System für Design-System-Automatisierung.

Die bestehende Dokumentation befindet sich bereits in:

```text
docs/
└── Astro Starlight
```

Diese Dokumentation richtet sich primär an **Konsumenten des Tools**:

- Installation
- CLI Usage
- Configuration
- Commands
- Examples
- Workflows
- API/Feature Documentation

Diese Ebene sollte erhalten bleiben.

Mit zunehmender Komplexität des Rust Tools entsteht jedoch ein zweites Dokumentationsbedürfnis:

> Die Architektur und interne Funktionsweise des Tools müssen für Entwickler, Maintainer und AI Agents nachvollziehbar sein.

Daher sollte zwischen **Consumer Documentation** und **Engineering Documentation** unterschieden werden.

---

# 2. Drei Dokumentationsebenen

Das Projekt sollte langfristig drei verschiedene Ebenen haben.

```text
Documentation
│
├── Consumer Documentation
│   └── Astro Starlight
│
├── API / Code Documentation
│   └── rustdoc / cargo doc
│
└── Engineering / Architecture Documentation
    ├── Architecture
    ├── ADRs
    ├── Design Models
    ├── Diagrams
    └── Internal Workflows
```

Diese Ebenen haben unterschiedliche Zielgruppen.

### Consumer Documentation

Zielgruppe:

- Entwickler, die das Tool verwenden
- Projekte / Teams
- CI/CD Nutzer
- Design-System Consumer

Technologie:

**Astro Starlight**

---

### Code Documentation

Zielgruppe:

- Rust Entwickler
- Maintainer
- Contributors
- IDEs
- AI Coding Agents

Technologie:

**rustdoc / `cargo doc`**

---

### Architecture Documentation

Zielgruppe:

- Maintainer
- Software Architects
- Senior Engineers
- zukünftige Entwickler
- AI Agents

Technologien:

- Markdown
- Structurizr DSL
- Mermaid
- PlantUML
- ADRs

---

# 3. Rust Documentation

Rust bringt bereits ein sehr gutes natives Dokumentationssystem mit:

```bash
cargo doc
```

Damit wird die API-Dokumentation des Crates generiert. `cargo doc --open` baut die Dokumentation und öffnet sie direkt im Browser. Mit `--document-private-items` können auch interne Elemente dokumentiert werden.

Für das Projekt sollte deshalb konsequent `rustdoc` verwendet werden.

Beispiel:

```rust
/// Converts a Figma variable collection into CSS custom properties.
///
/// # Arguments
///
/// * `collection` - The normalized variable collection.
/// * `options` - CSS generation options.
///
/// # Returns
///
/// A collection of generated CSS custom properties.
///
/// # Errors
///
/// Returns an error if the collection contains invalid aliases.
pub fn compile_css(
    collection: &VariableCollection,
    options: &CssOptions,
) -> Result<CssOutput, CompileError> {
    // ...
}
```

Rustdoc sollte nicht nur für öffentliche APIs verwendet werden.

Auch wichtige interne Module sollten dokumentiert werden, wenn sie für das Verständnis der Architektur relevant sind.

---

# 4. Rust API Documentation vs. Architecture Documentation

Diese beiden Dinge sollten bewusst getrennt bleiben.

Rustdoc beantwortet:

> „Was macht diese Funktion / dieser Typ?“

Architecture Documentation beantwortet:

> „Warum existiert dieses Modul und wie hängt es mit dem Rest des Systems zusammen?“

Beispiel:

```text
rustdoc

TokenResolver::resolve()
```

erklärt die API.

Architecture Documentation erklärt:

```text
Figma API
    ↓
Parser
    ↓
Normalizer
    ↓
Design Model
    ↓
Alias Resolver
    ↓
Compiler
```

Beides ist notwendig.

---

# 5. docs.rs

Falls das Rust-Projekt irgendwann als öffentliches Crate veröffentlicht wird, kann `docs.rs` die Rust API Documentation automatisch aus den Crate-Releases erzeugen. docs.rs verwendet dafür rustdoc.

Für ein internes Unternehmensprojekt ist das nicht zwingend relevant.

Die Architektur sollte aber kompatibel mit diesem Modell bleiben.

---

# 6. mdBook

**mdBook** ist eine weitere Option für technische Dokumentation.

Es erzeugt aus Markdown eine strukturierte Online-Dokumentation bzw. ein „Book“.

Rust selbst verwendet mdBook unter anderem für technische Bücher wie den Cargo Book.

Für dieses Projekt würde ich mdBook allerdings **nicht zusätzlich zu Astro Starlight einführen**, solange Starlight bereits vorhanden ist.

Starlight sollte die Consumer Documentation bleiben.

mdBook wäre nur dann interessant, wenn eine separate, stark technische Developer-Handbook-Struktur sinnvoll wird.

---

# 7. Astro Starlight bleibt die Consumer Documentation

Die bestehende Starlight-App sollte nicht durch rustdoc ersetzt werden.

Sie ist die richtige Ebene für:

```text
Getting Started
Installation
CLI
Configuration
Examples
Guides
Recipes
Troubleshooting
Reference
Migration Guides
```

Beispiel:

```text
docs/
├── src/
│   └── content/
│       └── docs/
│           ├── getting-started/
│           ├── guides/
│           ├── cli/
│           ├── configuration/
│           ├── reference/
│           └── examples/
```

Die Starlight-Dokumentation beschreibt:

> **Wie benutze ich das Tool?**

---

# 8. Engineering Documentation

Zusätzlich sollte es eine Engineering Documentation geben.

Beispiel:

```text
docs/
├── consumer/
│   └── Astro Starlight
│
└── engineering/
    ├── architecture/
    ├── decisions/
    ├── concepts/
    ├── development/
    └── diagrams/
```

Diese Dokumentation beschreibt:

> **Wie funktioniert das Tool intern und warum ist es so gebaut?**

---

# 9. Architecture as Code

Für die Architektur sollte möglichst **Diagram as Code** verwendet werden.

Nicht:

```text
Screenshot.png
```

oder:

```text
Figma architecture diagram
```

sondern:

```text
workspace.dsl
architecture.puml
architecture.mmd
```

Damit können Architekturdiagramme:

- versioniert
- diffed
- reviewed
- automatisch generiert
- von AI Agents verändert
- in CI validiert

werden.

Das ist insbesondere für ein AI-unterstütztes Projekt wichtig.

---

# 10. Structurizr

Für die eigentliche Softwarearchitektur ist **Structurizr DSL** besonders interessant.

Structurizr ist explizit ein **„models as code“**-Werkzeug für das C4-Modell. Ein einzelnes Modell kann mehrere Architekturdiagramme erzeugen.

Beispiel:

```text
Architecture Model
│
├── System Context
├── Container
├── Component
├── Deployment
└── Dynamic Views
```

Ein Vorteil gegenüber vielen klassischen Diagram-as-Code-Systemen:

> Model und Darstellung können getrennt werden.

Das ist für AI-generierte Architektur besonders interessant.

Structurizr unterstützt außerdem Export nach PlantUML und Mermaid.

---

# 11. Empfohlene Architekturmodellierung

Für das Rust Tool sollte die Architektur beispielsweise auf C4-Ebenen dokumentiert werden.

## Level 1 — System Context

```text
Designer
    ↓
Design System Compiler
    ↓
Figma
    ↓
Frontend Projects
```

## Level 2 — Containers

```text
Rust CLI
├── Figma Client
├── Parser
├── Design Model
├── Resolver
├── Compiler
├── Validators
└── Output Generators
```

## Level 3 — Components

Beispielsweise:

```text
Design Model
├── Token Model
├── Collection Model
├── Mode Model
├── Alias Model
├── Semantic Model
└── Component Model
```

## Level 4 — Implementation

Hier kann klassische Code-/Modul-Dokumentation verwendet werden.

---

# 12. PlantUML

**PlantUML** sollte als zweite wichtige Architektur-/UML-Technologie berücksichtigt werden.

Besonders geeignet für:

- Class Diagrams
- Sequence Diagrams
- Component Diagrams
- State Diagrams
- Activity Diagrams
- Deployment Diagrams

Beispiel:

```plantuml
@startuml

FigmaClient --> Parser
Parser --> DesignModel
DesignModel --> Resolver
Resolver --> Compiler
Compiler --> CssGenerator

@enduml
```

PlantUML ist besonders interessant, wenn tatsächlich **klassisches UML** statt primär C4/Architektur benötigt wird.

---

# 13. Mermaid

Mermaid sollte für einfache Diagramme innerhalb der bestehenden Starlight-Dokumentation verwendet werden.

Geeignet für:

- Flowcharts
- Sequence Diagrams
- State Diagrams
- einfache Architecture Diagrams
- GitHub/Markdown Integration

Mermaid besitzt inzwischen auch eine eigene Architecture-Diagram-Syntax.

Beispiel:

```mermaid
flowchart LR
    Figma --> Parser
    Parser --> Model
    Model --> Compiler
    Compiler --> CSS
```

Mermaid ist damit besonders geeignet für:

> „Diagramm direkt neben dem erklärenden Markdown.“

---

# 14. D2

**D2** sollte als weiteres Diagram-as-Code-Werkzeug evaluiert werden.

D2 ist interessant für:

- Architekturdiagramme
- System Maps
- technische Visualisierungen
- automatisch generierte Diagramme

Es kann eine Alternative zu Mermaid oder PlantUML sein, wenn Layout und visuelle Qualität wichtiger werden.

Es sollte aber zunächst nicht zwingend in den Stack aufgenommen werden.

---

# 15. Structurizr als Source of Truth

Eine mögliche Strategie:

```text
                Structurizr DSL
                       │
                 Architecture Model
                       │
          ┌────────────┼────────────┐
          ▼            ▼            ▼
       Structurizr   PlantUML     Mermaid
          │            │            │
          ▼            ▼            ▼
      Architecture    UML       Markdown
       diagrams      diagrams     docs
```

Structurizr kann Workspaces aus DSL erstellen und Views anschließend nach PlantUML oder Mermaid exportieren.

Dadurch müssen nicht mehrere unabhängige Diagramme gepflegt werden.

---

# 16. ADRs — Architecture Decision Records

Neben Diagrammen sollten Architekturentscheidungen als ADRs dokumentiert werden.

Beispiel:

```text
docs/engineering/decisions/

0001-use-rust.md
0002-design-model-as-ir.md
0003-use-structurizr-for-architecture.md
0004-css-is-an-output-not-the-domain-model.md
0005-failure-strategy.md
0006-plugin-architecture.md
```

Ein ADR sollte ungefähr enthalten:

```text
# ADR-0004: CSS is an Output, Not the Domain Model

## Status

Accepted

## Context

The system generates CSS from Figma variables.

## Decision

The internal representation will be framework-independent.

CSS is treated as one compiler target.

## Consequences

Positive:
- multiple output formats
- future AI/agent integration
- framework independence

Negative:
- additional abstraction layer
```

ADRs sind besonders wertvoll für AI Agents, weil sie nicht nur zeigen **was** implementiert wurde, sondern **warum**.

---

# 17. Architecture Documentation sollte maschinenlesbar sein

Eine wichtige Eigenschaft der gesamten Dokumentationsstrategie:

```text
Source Code
    +
Architecture DSL
    +
ADRs
    +
Markdown
    +
Design Model
```

sollten alle im Repository liegen.

Damit kann ein AI Agent später einen wesentlich besseren Kontext aufbauen.

Beispielsweise:

```text
Qwen
 │
 ├── src/
 ├── Cargo.toml
 ├── architecture/
 ├── ADRs
 ├── design-model/
 └── docs/
       │
       ▼
Architecture understanding
```

---

# 18. AI-generated Architecture

Langfristig sollte ein AI Agent die Architektur nicht aus Screenshots ableiten müssen.

Besser:

```text
Codebase
   ↓
AI
   ↓
Structurizr DSL
   ↓
Architecture Model
   ↓
Diagram
```

Das ermöglicht auch automatisierte Architekturupdates.

Beispiel:

```text
Pull Request
     ↓
AI analyzes changed modules
     ↓
Detect architecture impact
     ↓
Update architecture DSL
     ↓
Generate diagram diff
     ↓
Review in Pull Request
```

Structurizr beschreibt genau diese „AI-friendly“ Eigenschaften: textbasierte Architektur, Git-Versionierung und die Möglichkeit, dass Agents Architekturdiagramme aus einer Codebase generieren oder bei Codeänderungen DSL-Änderungen vorschlagen.

---

# 19. Documentation Architecture

Eine mögliche Zielstruktur:

```text
repository/
│
├── src/
│
├── Cargo.toml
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
│       │   ├── system-context.dsl
│       │   ├── container.dsl
│       │   └── component.dsl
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
│       │   └── compiler.md
│       │
│       ├── development/
│       │   ├── contributing.md
│       │   ├── testing.md
│       │   └── release.md
│       │
│       └── diagrams/
│           ├── sequence/
│           ├── components/
│           └── generated/
│
└── target/
    └── doc/
        └── rustdoc
```

Die konkrete Struktur sollte nach Sichtung des aktuellen Repository Trees angepasst werden.

---

# 20. Tooling Stack

Eine mögliche Zielauswahl:

| Aufgabe                     | Tool                           |
| --------------------------- | ------------------------------ |
| Consumer Documentation      | Astro Starlight                |
| Rust API Docs               | rustdoc / `cargo doc`          |
| Public Rust API Hosting     | docs.rs                        |
| Technical Book              | mdBook, optional               |
| Architecture Model          | Structurizr DSL                |
| C4 Architecture             | Structurizr                    |
| Classic UML                 | PlantUML                       |
| Markdown Diagrams           | Mermaid                        |
| Alternative Diagram-as-Code | D2                             |
| Architecture Decisions      | ADR Markdown                   |
| Source Control              | Git                            |
| AI Context                  | Repository + DSL + ADRs + Docs |

---

# 21. Prinzip: Eine Information, eine Source of Truth

Es sollte vermieden werden, dieselbe Information mehrfach manuell zu pflegen.

Beispiel:

Nicht:

```text
architecture.png
architecture.md
architecture.puml
architecture.mmd
```

als vier unabhängige Quellen.

Besser:

```text
workspace.dsl
       │
       ├── Structurizr
       ├── PlantUML
       └── Mermaid
```

Ebenso:

```text
Design Model
       │
       ├── CSS
       ├── TypeScript
       ├── JSON
       └── Agent Schema
```

---

# 22. Dokumentation als Teil der Softwarearchitektur

Die Dokumentation sollte nicht als nachträgliche Aufgabe betrachtet werden.

Für dieses Projekt ist sie ein Teil des Systems.

```text
                    Repository
                        │
        ┌───────────────┼────────────────┐
        ▼               ▼                ▼
     Source          Design Model    Architecture
        │               │                │
        ▼               ▼                ▼
     rustdoc          Outputs           DSL
        │                                │
        └───────────────┬────────────────┘
                        ▼
                     Docs
```

Dadurch entsteht ein Repository, das sowohl für Menschen als auch für AI Agents verständlich ist.

---

# 23. Zielbild

Das langfristige Repository sollte sich ungefähr so anfühlen:

```text
Design System Compiler
│
├── source code
│
├── design model
│
├── architecture model
│
├── ADRs
│
├── consumer documentation
│
├── API documentation
│
└── generated artifacts
```

Die einzelnen Ebenen haben klare Verantwortlichkeiten.

### Starlight

> How do I use it?

### rustdoc

> What does the code/API do?

### Architecture Docs

> How does the system work?

### ADRs

> Why was it designed this way?

### Structurizr

> What are the architectural relationships?

### Design Model

> What does the design system mean?

---

# 24. Langfristige Vision

Die Kombination aus Rust, Design-System-Compiler, Architecture-as-Code und AI-fähiger Dokumentation eröffnet eine interessante Möglichkeit:

```text
                Codebase
                   │
                   ▼
                 Qwen
                   │
          ┌────────┼────────┐
          ▼        ▼        ▼
       Source    Design   Architecture
       analysis  Model     Model
          │        │        │
          ▼        ▼        ▼
       rustdoc    CSS     Structurizr
                         / PlantUML
                            │
                            ▼
                      Documentation
```

Damit wird Dokumentation nicht nur ein statischer Output.

Sie wird Teil eines **maschinenlesbaren Engineering Models**.

Das ist besonders relevant für die zukünftige AI-native Entwicklung:

> Je besser Code, Architektur, Design-System und Entscheidungen als strukturierte Daten im Repository vorliegen, desto besser können AI Agents das System verstehen, verändern und erweitern.

---

# 25. Nächster Schritt

Bevor eine finale Dokumentationsstruktur festgelegt wird, sollte der aktuelle Repository Tree analysiert werden.

Dafür einfach den Tree schicken, beispielsweise:

```bash
tree -a -L 3
```

oder, falls `tree` nicht installiert ist:

```bash
find . -maxdepth 3 -type f | sort
```

Besonders interessant sind:

```text
Cargo.toml
src/
docs/
scripts/
tests/
examples/
crates/
packages/
```

Auf Basis des tatsächlichen Trees kann anschließend eine **konkrete Documentation & Architecture Map** erstellt werden:

```text
existing repository
        ↓
current architecture
        ↓
documentation gaps
        ↓
proposed structure
        ↓
Structurizr model
        ↓
ADR roadmap
        ↓
rustdoc strategy
        ↓
Starlight information architecture
```

Dabei sollte zunächst möglichst wenig umgebaut werden. Ziel ist eine **inkrementelle Architektur**, die mit dem bestehenden Projekt funktioniert und gleichzeitig auf die spätere Komplexität des Tools vorbereitet ist.

# MEMO

**An:** Entwicklungs- & Architektur-Team  
**Von:** ARTX CLI Architekt  
**Datum:** 27. August 2026  
**Betreff:** Übersicht: Diagrammsysteme & Tools für die Projekt-Dokumentation

---

### 1. Ausgangslage & Ziel

Um die Hexagonale Architektur (Ports, Adapters, Domain, CLI) unseres Rust Workspaces nachhaltig zu dokumentieren, untersuchen wir Alternativen und Ergänzungen zu **Mermaid.js**. Ziel ist eine effiziente Kombination aus manuellen Architektur-Skizzen und automatisch generierten Code-Diagrammen.

---

### 2. Evaluierte Diagramm-Tools & DSLs

#### A. Moderne Architektur-DSLs

- **D2 (Declarative Diagramming):** Modernste Syntax mit hervorragendem Auto-Layout und sauberen Themes. Ideal für detaillierte Systemarchitekturen und Ablaufdiagramme außerhalb von GitHub-Markdown[cite: 3].
- **Structurizr DSL (C4 Model):** Branchenstandard für High-Level-Architektur[cite: 3]. Ermöglicht es, ein einzelnes Systemmodell zu definieren und daraus Kontext-, Container- und Komponenten-Diagramme abzuleiten[cite: 3].
- **Diagrams (Python DSL):** Erlaubt das Definieren von Infrastruktur und Datenflüssen direkt in Python-Code (besonders stark für Cloud/DevOps-Kontexte).

#### B. UML & Klassische Standards

- **PlantUML:** Vollständiger UML-Standard (Sequenz-, Modul-, Klassendiagramme)[cite: 3]. Sehr mächtig für tiefgehende Schnittstellen-Spezifikationen[cite: 3], benötigt jedoch Java/Graphviz als Runtime.
- **Graphviz (DOT):** Tiefsitzende Graph-Engine[cite: 3]. Wird selten direkt geschrieben, dient aber als Export-Format für viele automatisierte Tools[cite: 3].

#### C. Automatische Rust-Code-Generatoren (CLI)

- **cargo-deps:** Erzeugt aus der `Cargo.toml` automatisch eine Übersicht aller Crate-Abhängigkeiten als Graphviz-Datei (`.dot` / `.svg`)[cite: 3].
- **cargo-modules:** Visualisiert die interne Modul- und Trait-Struktur einzelner Crates direkt im Terminal[cite: 1, 3].
- **rust-callgraphs:** Baut Funktions-Aufrufgraphen zur Analyse von Datenflüssen auf Code-Ebene.

---

### 3. Vergleichstabelle

| Tool / DSL      | Typ / Runtime   | Haupt-Einsatzbereich         | Vorteile für ARTX CLI                        |
| :-------------- | :-------------- | :--------------------------- | :------------------------------------------- |
| **Mermaid.js**  | Markdown Native | Quick-Specs, GitHub README   | Funktioniert nativ in GitHub/GitLab[cite: 3] |
| **D2**          | CLI / Go        | System-Design & Dokus        | Perfektes Layout, modernstes Design[cite: 3] |
| **Structurizr** | Java / CLI      | C4 Enterprise Architektur    | Standardisierter Multi-Level-Ansatz[cite: 3] |
| **PlantUML**    | Java / Graphviz | Detaillierte UML & Sequenzen | Bietet fast jede UML-Diagrammart[cite: 3]    |
| **cargo-deps**  | Rust CLI        | Automatische Abhängigkeiten  | Kein Aufwand, liest direkte Crates[cite: 3]  |

---

### 4. Empfehlungs-Strategie

1. **GitHub README & Schnelldokumentation:** Wir nutzen weiterhin **Mermaid.js** direkt in den `.md`-Dateien für schnelle Übersichtsskizzen[cite: 3].
2. **Architektur-Spezifikationen:** Für komplexe Auswertungen der Hexagonalen Architektur setzen wir auf **D2** oder **Structurizr**[cite: 3].
3. **Build-Pipeline-Integration:** In der CI/CD wird **`cargo-deps`** eingebunden, um bei jedem Release automatisch ein aktuelles Abhängigkeitsdiagramm der Workspace-Crates zu generieren[cite: 3].

# Artc CLI

# ARTX CLI Workspace

Ein modularer, hochperformanter Compiler und Transformer für **Design Tokens** und **UI-Komponenten**, entwickelt in Rust als **Cargo Workspace** auf Basis der **Hexagonalen Architektur (Ports & Adapters)**.

---

## 🏗 Architekturübersicht

Das Projekt ist streng nach Hexagonaler Architektur aufgebaut, um die Kern-Domänenlogik vollständig von externen Eingabequellen (Figma, Dateien) und Ausgabedaten (React, CSS, SCSS, Storybook) zu entkoppeln:

```text
crates/
├── domain/                  # CORE: Reine Geschäftslogik (Keine externen Abhängigkeiten)
│   ├── tokens/              # Token AST, Expression Parser, Color/Typography Handler
│   └── components/          # Komponenten-Architektur & Modellen
│
├── ports/                   # INTERFACES: Abstraktionen (Traits) für Inputs & Outputs
│   ├── inbound/             # Trait-Definitionen für Token-/Komponenten-Import
│   └── outbound/            # Trait-Definitionen für Code-Generatoren & Sinks
│
├── adapters/                # IMPLEMENTIERUNGEN: Konkrete Treiber & Formate
│   ├── inbound/             # Inputs (Figma API, JSON/YAML File Parser, Scale Presets)
│   │   ├── components-json
│   │   ├── tokens-figma
│   │   ├── tokens-file
│   │   ├── tokens-preset
│   │   └── tokens-scale
│   └── outbound/            # Outputs (Code-Generatoren & Storage Sinks)
│       ├── render-css / render-scss / render-js / render-json
│       ├── render-dtcg / render-hbs / render-react / render-storybook
│       ├── render-manifest
│       └── sink-fs
│
└── cli/                     # APPLICATION ENTRYPOINT: CLI Command Handlers & Config
```

## 📚 Code-Dokumentation mit rustdoc

### Dokumentation generieren & anzeigen

```bash
# Gesamte Workspace-Dokumentation bauen und im Browser öffnen
cargo doc --workspace --no-deps --open

# Inklusive privater/interner Funktionen & Typen
cargo doc --workspace --document-private-items --open
```

## 🔍 Architektur-Visualisierung (cargo-modules)

```bash
# Tool einmalig installieren
cargo install cargo-modules

# Modulbaum eines spezifischen Crates anzeigen (z.B. Domain Tokens)
cargo modules structure --package artx-cli-domain-tokens
```

```bash
# Gesamten Workspace kompilieren
cargo build --workspace

# Alle Unit- und Integrationstests ausführen
cargo test --workspace

# CLI lokal ausführen
cargo run --bin artx -- --help
```

# Work Queue

## Today — 2026-07-14

### doing
- **Epic: Hexagonal restructure to two-domain platform (tokens + components).**
  Refactor the `artx-cli` workspace into strict ports-and-adapters crates using
  the `artx-<layer>-<role>-<subject>` convention, then add the component domain
  and code-generation adapters. See `architecture/04-crate-map.md` for the target
  tree, naming rules, and file-move map; `architecture/02-hexagonal-principles.md`
  for the enforced dependency rules.

### Decision baseline (accepted)
- **Two pure domains**: `artx-domain-tokens` (existing token logic) and
  `artx-domain-components` (new UI component AST). Domains never depend on each
  other; cross-domain composition happens in the CLI.
- **Ports split by direction**: `artx-port-inbound` (source/reader traits),
  `artx-port-outbound` (render + sink + publish/report traits). `sink` is one of
  several outbound ports, so `outbound` is the umbrella (not `sink_ports`).
- **Naming convention**: every crate `artx-<layer>-<role>-<subject>`; directories
  group by layer/direction; no redundant `_adapter` suffix; role nouns
  (`tokens`/`components`/`render`/`sink`) with tech/target as trailing subject.
- **Dependency rules** (compiler-enforced via Cargo.toml): domain→nobody,
  ports→domain only, adapters→ports only (never each other, never cli),
  cli→everything (DI/composition root).
- **Outbound contract unchanged**: CSS/SCSS/JS/JSON/manifest/storybook output must
  stay byte-stable across the restructure (parity tests guard this).
- **Legacy parser/generator** become inbound adapters
  (`artx-adapter-tokens-file`, `artx-adapter-tokens-preset`).

### todo

#### Phase 0 — scaffold + guardrails
- Create the target directory tree under `crates/` (domain/ ports/ adapters/).
- Add root `Cargo.toml` workspace members for the new crate paths.
- Add a parity baseline: snapshot current `artx build` outputs for
  minimal/website/storybook examples to diff against after each phase.

#### Phase 1 — extract ports
- Create `artx-port-inbound` from `core/src/ports/source.rs` (`TokenSource`;
  add `ComponentSpecSource` trait stub).
- Create `artx-port-outbound` from `core/src/ports/{renderer,sink,publish,report}.rs`
  (add `ComponentRenderer` trait stub).
- Ports depend only on `artx-domain-tokens` (and later `artx-domain-components`).

#### Phase 2 — split core into domain-tokens
- Move `core/src/model/*` + `core/src/domain/*` into `artx-domain-tokens`
  (`ast`, `resolve`, `expr`, `handlers` modules).
- Remove `serde` from the token domain where it is adapter-only; keep pure types.
- Re-export a stable domain API surface for ports/adapters/cli.

#### Phase 3 — migrate inbound adapters
- `crates/parser/*` → `artx-adapter-tokens-file` (implements `TokenSource`;
  keeps JSON/YAML + DTCG 2025.10 resolver).
- `crates/generator/*` → `artx-adapter-tokens-preset` (implements `TokenSource`).

#### Phase 4 — migrate outbound adapters
- `crates/renderer/{css,scss,js,json,manifest,storybook}` →
  `artx-adapter-render-*` (implement `TokenRenderer`).
- Add `artx-adapter-sink-fs` (implements `FileSink`); move CLI file-write logic
  behind it.

#### Phase 5 — rewire CLI as composition root
- Update `artx-cli` deps to the new crate names; bind concrete adapters to ports
  via DI in the command handlers.
- Keep the clap surface + `artx.config.yaml` schema stable.
- Green: `cargo test --workspace`, `cargo build --release`, output parity vs Phase 0.

#### Phase 6 — component domain (new capability)
- Define `artx-domain-components` AST: component, props, states, slots, variants,
  token bindings (references into resolved tokens via ports, not a direct dep).
- Add `artx-adapter-components-json` (spec JSON → `ComponentSpecSource`).
- Add `artx-adapter-render-react` (AST → TSX) and `artx-adapter-render-hbs`
  (AST → Handlebars + Zag.js binder).
- Add `component` CLI command(s) + config surface; docs + examples.

#### Phase 7 — verification + docs
- Parity + unit tests per crate boundary; dependency-rule check (deny illegal deps).
- Update `docs/` (architecture, crate map, config) and `.prompt` architecture docs.
- Update `schemas/` for component spec + component output config.

### blocked
- None.

### done
- **Naming/architecture convention accepted** (2026-07-14): `artx-<layer>-<role>-<subject>`,
  two-domain hexagon, direction-split ports, compiler-enforced dependency rules.
  Documented across `architecture/01..06` + `04-crate-map.md` file-move map.
- **Storybook example: per-set token folders + resolver responsive** (2026-07-14):
  reorganized `examples/storybook/tokens/` into one folder per set
  (`breakpoints/`, `colors/`, `spacing/`, `typography/`); numeric-ordered
  `vp-<N>-<label>` naming; added responsive spacing (resolver + `spacing-responsive`
  domain + story). All domains validate/build; Storybook + biome clean. (`c0e9918`)
- **Typography-scale presets: DTCG resolver responsive sets** (2026-07-14): added a
  `tokens/` set (resolver + 6 viewport files) to all 8 `@artx/typography-scale-*`
  packages; renamed `responsive/`→`tokens/`, `tokens.json`→`scale.json`, dropped the
  YAML duplicate; updated `package.json` exports/files + READMEs. All 8 resolvers
  validate; verified per-viewport CSS. (`4531d53`, `a976620`)
- **DTCG 2025.10 resolver engine** (file/mode responsive) implemented, wired into
  config/build/validate, tested, documented. (`c0e9918`)
- DTCG strict-alignment rollout (schema + parser hard-fail on object dimensions +
  example migration) — see prior archive below.

---

## Archive — DTCG strict-alignment rollout (completed)

- `schemas/breakpoints.schema.json` dimension migrated to scalar string pattern.
- Parsers HARD-FAIL on object-form dimension/number `$value`; DTCG alias strings
  pass through for the resolver. Focused unit tests added.
- Example token migration: `examples/minimal`, `packages/artx-website`,
  `examples/storybook` moved to scalar dimensions + file/mode responsive.
- Config model/schema gained `source.overrides` (ordered override-file merges).
- Known follow-up: composite typography sub-property alias resolution
  (`{font.family.sans}` inside a `typography` `$value`) is a not-yet-rendered path.

## Queue rules (solo mode)
- Keep this file rolling (no sprint cadence required).
- Prioritize the top epic in `doing`; work phases in order.
- Move completed items to `done` with short outcome text + commit SHA.
- Archive older entries when this file gets long.


# todo refactor the file naming and the folder structure off the rust app

Du bist ein erfahrener Rust-Softwarearchitekt. Ich habe ein bestehendes CLI-Tool namens "artx", das über einen Cargo-Workspace organisiert ist. Aktuell verarbeitet es Design-Tokens nach dem DTCG-Standard. Ich möchte dieses Projekt nun restrukturieren, um eine saubere, hochgradig skalierbare Hexagonale Architektur ("Ports & Adapters") zu etablieren. 

Zukünftig soll das System nicht nur Tokens verarbeiten, sondern auch UI-Komponenten-Spezifikationen (z. B. aus JSON) in lauffähigen Code für verschiedene Frameworks (HTML, React, Handlebars + Zag.js) übersetzen.

Hier ist meine aktuelle Ordnerstruktur im Workspace:
[Füge hier den originalen Tree aus deinem vorherigen Post ein, oder verweise auf die bestehenden Crates: cli, core, generator, parser, renderer]

Bitte erstelle einen detaillierten Refactoring-Plan und generiere die notwendigen Konfigurationsdateien (Cargo.tomls), um das Projekt in folgende Struktur zu überführen:

---

### DIE ZIEL-ARCHITEKTUR (Workspace-Layout)

/crates
├── cli                      # Der primäre Inbound-Adapter (Das ausführbare CLI-Interface)
│
├── core                     # Die Domänen-Logik (Reines Rust, absolut IO-frei)
│   ├── token_domain         # Domäne 1: DTCG Token AST, Resolution, Math-Expressions
│   └── component_domain     # Domäne 2: UI-Komponenten AST (Properties, States, Slots)
│
├── ports                    # Die Verträge (Ausschließlich Rust Traits)
│   ├── source_ports         # Inbound: z.B. TokenSourceReader, ComponentSpecReader
│   └── sink_ports           # Outbound: z.B. FileWriteSink, CodeEmitSink
│
├── inbound_adapters         # Eingangs-Adapter (Implementieren Inbound-Szenarien / Treiber)
│   ├── source_yaml_adapter  # Liest YAML-Tokens -> parsed in token_domain
│   ├── source_figma_adapter # (Geplant) Holt Figma API -> parsed in token_domain
│   └── spec_json_adapter    # Liest UI-Spezifikations-JSON -> parsed in component_domain
│
└── outbound_adapters        # Ausgangs-Adapter (Generatoren / Driven Adapters)
    ├── render_css_adapter   # Nimmt resolved Tokens -> schreibt CSS/SCSS
    ├── render_react_adapter # Nimmt Component-AST -> schreibt TSX-Code
    └── render_hbs_adapter   # Nimmt Component-AST -> schreibt Handlebars + Zag-JS-Binder

---

### STRIKTE ARCHITEKTUR-REGELN (Dependency Rules)

Damit die hexagonale Trennung in Rust sauber bleibt, müssen folgende Abhängigkeitsregeln in den `Cargo.toml`-Dateien erzwungen werden:

1. **Die Kern-Domänen (`core/*`)** dürfen von absolut NIEMANDEM außerhalb des `core`-Verzeichnisses abhängen. Sie enthalten reine Business-Logik und Datenstrukturen.
2. **Die Ports (`ports/*`)** hängen nur von den entsprechenden Domänen (`core/*`) ab, um deren Typen in den Traits nutzen zu können.
3. **Die Adapters (`*_adapters`)** hängen von den `ports/*` ab, um deren Traits zu implementieren (Outbound) oder aufzurufen (Inbound). Sie dürfen untereinander KEINE Abhängigkeiten haben.
4. **Das CLI-Crate (`cli`)** ist der Orchestrator. Es darf von allen Crates abhängen, um im Dependency-Injection-Stil die konkreten Adapter an die Ports der Domänen zu binden.

---

### AUFGABE FÜR DICH (Schritt-für-Schritt-Refactoring)

1. **Datei-Verschiebe-Plan:** Sage mir genau, welche meiner aktuellen Dateien aus `crates/core/src/...` (z.B. `expression_eval.rs`, `domain/colors`, `ports/renderer.rs`) in welches neue Crate verschoben werden müssen.
2. **Cargo.toml-Dateien:** Erstelle die `Cargo.toml` für das neue Root-Workspace-Verzeichnis sowie exemplarisch für:
   - `crates/core/token_domain`
   - `crates/ports/source_ports`
   - `crates/inbound_adapters/source_yaml_adapter`
3. **Trait-Beispiel (Ports):** Zeige mir anhand eines Rust-Code-Beispiels, wie die Entkopplung über einen Port zwischen `source_yaml_adapter` und der `token_domain` über ein Trait in `source_ports` sauber definiert und im CLI-Handler instanziiert wird.

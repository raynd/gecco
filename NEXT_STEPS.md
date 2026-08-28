# ArtX Project: Next Steps & Engineering Roadmap

## Core Assumptions & Context

- **Figma Adapter:** Operational and correctly renders responsive styles (Storybook reflects exact design token values).
- **Architecture Vision:** Framework-agnostic ecosystem supporting Next.js, Nuxt, SolidJS, Angular, Templating Engines (Twig, Nunjucks, Handlebars), and CMS platforms (AEM).

---

## Phase 0: Prerequisite Setup & Documentation

_Before executing code implementations, clean up existing internal memos to establish a clear tracking system._

### Memos & Knowledge Base

- Audit and organize draft memos in `notes/` into structured tracking documents.

### Documentation Architecture

Establish two distinct documentation pathways alongside existing API docs:

1. **Consumer Documentation:** Overview of ArtX, core capabilities, setup, and usage guides.
2. **Developer Guide:** Internal architecture rules, contributor workflows, and maintenance guides.
3. **API Documentation:** Rustdoc is already generated and located at `packages/artx-cli/target/doc`.

---

## Phase 1: Repository Hygiene & Governance

### Monorepo Cleanup

- [ ] **Remove Root Biome Configuration:** Remove Biome from the monorepo root. Re-scope Biome configurations strictly to individual JavaScript/TypeScript packages.
- [ ] **Domain Configuration Examples:** Create comprehensive example configurations demonstrating per-domain setups.

---

## Phase 2: Core Engineering & Quality Assurance

### Rust Ecosystem

- [ ] **Code Quality & Refactoring:** Refactor Rust crates to adhere to clean code principles.
- [ ] **Testing Infrastructure:** Increase test coverage (unit and integration tests).
- [ ] **Abstraction Layer & Contracts:** Design an abstraction layer for Rust crates to improve reusability. Standardize data contracts between DTCG (Design Tokens Community Group), Figma inbound/outbound adapters, and internal representations.

### JavaScript/TypeScript Ecosystem

- [ ] Refactor JS/TS packages to meet clean code standards and add comprehensive unit tests.

### Framework & Platform Adapters

Refactor the following adapters to clean code standards and introduce full test suites:

- [ ] Core Adapters: Figma, Storybook
- [ ] Framework Adapters: React, Vue, Angular, Svelte, Lit, Solid

---

## Phase 3: Headless Architecture & AI Harnessing

### Headless Component Engine

- Implement a headless component architecture that strictly separates functional logic from the presentational layer.
- Leverage existing Figma components as the source of truth for visual representation.

### Automated Testing & AI Generation Harness

- **Visual Regression Testing:** Initialize Playwright for automated visual regression tests comparing output against Figma sources.
- **MCP Server Integration:** Integrate Model Context Protocol (MCP) servers with explicit component capability rules so AI agents understand each component's intent and boundaries.
- **Autonomous Library Harness:** Establish an end-to-end workflow to auto-generate and validate entire frontend component libraries from Figma definitions.

---

## Phase 4: Application Accelerators

Develop framework-agnostic kickstarter templates and application accelerators tailored for:

- [ ] Content & Editorial Applications
- [ ] E-Commerce Solutions
- [ ] Dashboards & Enterprise Applications

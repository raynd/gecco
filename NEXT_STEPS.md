# ArtX Project: Next Steps & Engineering Roadmap

## Core Assumptions & Context

- **Figma Adapter:** Operational and correctly renders responsive styles (Storybook reflects exact design token values).
- **Architecture Vision:** Framework-agnostic ecosystem supporting Next.js, Nuxt, SolidJS, Angular, Templating Engines (Twig, Nunjucks, Handlebars), and CMS platforms (AEM).

---

## Phase 0: Prerequisite Setup & Documentation

_Before executing code implementations, clean up existing internal memos to establish a clear tracking system._

### Memos & Knowledge Base

- [x] Audit and organize draft memos in `notes/` into structured tracking
      documents — see `.notes/README.md` (memos consolidated, superseded
      drafts dropped) and `.prompt/README.md` (AI-facing context split from
      human-facing strategy, plus a new `.prompt/skills.md` for role-based
      best practices).

### Documentation Architecture

Two distinct documentation pathways now exist alongside API docs, split by
audience (see `docs-developer/.../decisions/0001-two-documentation-apps.mdx`):

1. **Consumer Documentation** (`docs-consumer/`, `@raynd/artx-docs-consumer`) —
   overview of ArtX, core capabilities, setup, and usage guides.
2. **Developer Guide** (`docs-developer/`, `@raynd/artx-docs-developer`) —
   internal architecture, ADRs, contributor workflows, and maintenance
   guides, plus Mermaid diagrams (Structurizr-based auto-generation planned
   as a follow-up).
3. **API Documentation:** Rustdoc, generated via `pnpm --filter
   @raynd/artx-docs-developer run rustdoc` (`cargo doc --workspace
   --no-deps`) into `packages/artx-cli/target/doc`, and linked (not copied)
   into the developer docs at `/rustdoc/` via a symlink.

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
- **Multi-target component generation:** extend the component domain toward
  a tech-agnostic compile step — one spec/AST compiles to multiple targets
  through the existing `ComponentRenderer` port. Beyond today's React (TSX)
  and Handlebars+Zag.js: Angular and Solid are candidates under
  consideration. A Mitosis-style approach (e.g. MDX authoring, a
  Mitosis-JSX intermediate) is one idea being explored, not a fixed
  decision — evaluate alternatives before committing.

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

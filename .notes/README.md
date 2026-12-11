# Notes

Human-facing strategy and vision memos. These are longer-form and narrative —
for the short, precise context AI coding agents load, see `.github/agent-context/` instead.

| File | Answers | Status |
| --- | --- | --- |
| [`architecture-and-documentation-strategy.md`](architecture-and-documentation-strategy.md) | How should GECCO's docs and architecture model evolve (Starlight, rustdoc, ADRs, diagrams-as-code)? | Partially implemented — see status box in the file |
| [`ai-native-vision.md`](ai-native-vision.md) | Where could GECCO go long-term as a design-system compiler with an AI/agent-facing capability layer? | Aspirational — not started |
| [`figma-api-reference.md`](figma-api-reference.md) | What Figma REST API endpoints, `jq` filters, and Figma→DTCG field mappings does the Figma source adapter rely on? | Working reference, kept in sync with the adapter as needed |

## Relationship to other docs

- **The roadmap below** is the authoritative, actionable plan (Phase 0–4),
  formerly kept in a separate root-level `NEXT_STEPS.md` — merged in here
  2026-09-01 since it was fully duplicative of this section and having two
  roadmap files invited drift. The memos in this folder are the deeper
  *why* behind roadmap items; the roadmap is the *what/when*.
- **`nodejs/apps/docs-developer/.../decisions/`** holds accepted architecture decisions
  (ADRs) once a proposal in these memos is actually adopted. A memo idea
  graduates into an ADR when it's decided, not before.
- **`.github/agent-context/`** is the condensed, AI-oriented counterpart of this folder.

## Roadmap (Phase 0–4)

**Core assumptions:** the Figma adapter is operational and correctly
renders responsive styles (Storybook reflects exact design token values).
The architecture vision is a framework-agnostic ecosystem — eventual
outputs for Next.js, Nuxt, SolidJS, Angular, templating engines (Twig,
Nunjucks, Handlebars), and CMS platforms (e.g. AEM).

### Phase 0 — Prerequisite setup & documentation — done

- [x] Consolidate draft memos into structured tracking docs — this file,
      plus `.github/agent-context/README.md` (AI-facing context split from human-facing
      strategy) and `.github/agent-context/skills.md` (role-based best practices).
- [x] Split documentation by audience: **consumer docs**
      (`nodejs/apps/docs-consumer/`, `@raynd/gecco-docs-consumer` — overview, setup,
      usage guides) and **developer docs** (`nodejs/apps/docs-developer/`,
      `@raynd/gecco-docs-developer` — architecture, ADRs, contributor
      workflows, Mermaid diagrams). See ADR
      `nodejs/apps/docs-developer/.../decisions/0001-two-documentation-apps.mdx`.
- [x] **API documentation:** rustdoc, generated via `pnpm --filter
      @raynd/gecco-docs-developer run rustdoc` (`cargo doc --workspace
      --no-deps`) into `rust/target/doc`, linked (not copied)
      into the developer docs at `/rustdoc/` via a symlink.

### Phase 1 — Repository hygiene & governance

- [ ] **Remove root Biome configuration:** rescope Biome strictly to
      individual JS/TS packages (no cross-package/root-wide config).
- [ ] **Domain configuration examples:** comprehensive example configs
      demonstrating per-domain setups.

### Phase 2 — Core engineering & quality assurance

- **Rust ecosystem:**
  - [ ] Clean-code refactor pass across crates.
  - [ ] Increase unit/integration test coverage.
  - [ ] Design a stable abstraction layer/contracts standardizing data
        between DTCG, Figma inbound/outbound adapters, and internal
        representations.
- **JS/TS ecosystem:**
  - [ ] Refactor packages to clean-code standards; add comprehensive unit
        tests.
- **Framework & platform adapters** (clean-code refactor + full test
  suites):
  - [ ] Core adapters: Figma, Storybook.
  - [ ] Framework adapters: React, Vue, Angular, Svelte, Lit, Solid.

### Phase 3 — Headless architecture & AI harnessing

- **Headless component engine:** strictly separate functional logic from
  the presentational layer; use existing Figma components as the source of
  truth for visual representation.
- **Multi-target component generation:** extend the component domain
  toward a tech-agnostic compile step — one spec/AST compiles to multiple
  targets through the existing `ComponentRenderer` port. Beyond today's
  React (TSX) and Handlebars+Zag.js: Angular and Solid are candidates under
  consideration. A Mitosis-style approach (e.g. MDX authoring, a
  Mitosis-JSX intermediate) is one idea being explored, not a fixed
  decision — evaluate alternatives before committing.
- **Visual regression testing:** Playwright, comparing output against
  Figma sources.
- **MCP server integration:** explicit component-capability rules so AI
  agents understand each component's intent and boundaries.
- **Autonomous library harness:** end-to-end workflow to auto-generate and
  validate entire frontend component libraries from Figma definitions.

### Phase 4 — Application accelerators

Framework-agnostic kickstarter templates and application accelerators for:

- [ ] Content & editorial applications.
- [ ] E-commerce solutions.
- [ ] Dashboards & enterprise applications.

## Archived / superseded

- The German-language draft of the architecture/documentation strategy memo
  and the flat `RUST-files.md` crate-file listing were dropped during this
  consolidation: the draft had no content not already in the English memo
  (confirmed by diff), and the file listing is superseded by
  `nodejs/apps/docs-developer/src/content/docs/architecture/crates.mdx`. Both are still
  recoverable from git history if needed.
- Root-level `NEXT_STEPS.md` was merged into the "Roadmap" section above
  (2026-09-01) and removed — its content is fully preserved here, nothing
  was dropped.

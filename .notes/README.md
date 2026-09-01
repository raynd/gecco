# Notes

Human-facing strategy and vision memos. These are longer-form and narrative —
for the short, precise context AI coding agents load, see `.prompt/` instead.

| File | Answers | Status |
| --- | --- | --- |
| [`architecture-and-documentation-strategy.md`](./architecture-and-documentation-strategy.md) | How should ARTX's docs and architecture model evolve (Starlight, rustdoc, ADRs, diagrams-as-code)? | Partially implemented — see status box in the file |
| [`ai-native-vision.md`](./ai-native-vision.md) | Where could ARTX go long-term as a design-system compiler with an AI/agent-facing capability layer? | Aspirational — not started |

## Relationship to other docs

- **`NEXT_STEPS.md`** (repo root) is the authoritative, actionable roadmap
  (Phase 0–4). The memos here are the deeper *why* behind roadmap items;
  `NEXT_STEPS.md` is the *what/when*. Read the roadmap first, come here for
  rationale.
- **`docs-developer/.../decisions/`** holds accepted architecture decisions
  (ADRs) once a proposal in these memos is actually adopted. A memo idea
  graduates into an ADR when it's decided, not before.
- **`.prompt/`** is the condensed, AI-oriented counterpart of this folder.

## NEXT_STEPS.md summary (Phase 0–4)

- **Phase 0 — Docs prerequisites:** consolidate these memos (this pass);
  consumer/developer/API docs split is done (ADR 0001, rustdoc symlinked into
  `docs-developer`).
- **Phase 1 — Repo hygiene:** finish scoping Biome per-package only (root
  Biome config removal), add example domain configs.
- **Phase 2 — Core quality:** Rust clean-code pass + test coverage increase;
  same for TS packages; adapter-by-adapter clean-code + test pass (Figma,
  Storybook, then framework renderers).
- **Phase 3 — Headless architecture & AI harness:** headless component
  engine (logic/presentation split), Playwright visual regression against
  Figma, MCP server component-capability rules, end-to-end
  Figma → component-library generation harness.
- **Phase 4 — Application accelerators:** framework-agnostic starter kits
  (content/editorial, e-commerce, dashboards).

## Archived / superseded

- The German-language draft of the architecture/documentation strategy memo
  and the flat `RUST-files.md` crate-file listing were dropped during this
  consolidation: the draft had no content not already in the English memo
  (confirmed by diff), and the file listing is superseded by
  `docs-developer/src/content/docs/architecture/crates.mdx`. Both are still
  recoverable from git history if needed.

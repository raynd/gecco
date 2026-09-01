# .prompt/

Short, precise jump-in context for AI coding agents working in this repo.
Longer-form human strategy/vision lives in `.notes/` instead.

| File | Read for |
| --- | --- |
| [`context.md`](./context.md) | Start here — one-sentence summary, repo map, architecture invariants, validation commands, pitfalls |
| [`codebase-summary.md`](./codebase-summary.md) | Deep architecture reference — hexagonal model, crate map, ports/adapters, SDLC/change policy |
| [`skills.md`](./skills.md) | Role-based best-practice lenses (Rust, design system, TS/frontend, docs) + cross-cutting principles |
| [`active-task.md`](./active-task.md) | Current focus, condensed milestone history, backlog |
| `plans/` | Completed feature plans kept for historical reference only |

Keep all of these in sync with the code on any architecturally relevant
change (see `codebase-summary.md` §6, change policy).

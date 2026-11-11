# .github/agent-context/

Short, precise jump-in context for AI coding agents working in this repo.
Longer-form human strategy/vision lives in `.notes/` instead.
Start with the repository-wide [`copilot-instructions.md`](../copilot-instructions.md);
task-specific, discoverable skills live in [`skills/`](../skills/).

| File | Read for |
| --- | --- |
| [`context.md`](./context.md) | Start here — one-sentence summary, repo map, architecture invariants, validation commands, pitfalls |
| [`codebase-summary.md`](./codebase-summary.md) | Deep architecture reference — hexagonal model, crate map, ports/adapters, SDLC/change policy |
| [`skills.md`](./skills.md) | Role-based best-practice lenses (Rust, design system, TS/frontend, docs) + cross-cutting principles |
| [`active-task.md`](./active-task.md) | Current focus + backlog (condensed — full dated history is `git log`) |

Keep all of these in sync with the code on any architecturally relevant
change (see `codebase-summary.md` §6, change policy). Completed plans are
deleted once their decisions/invariants are folded into `context.md` /
`codebase-summary.md` — don't keep finished plan documents around; they're
recoverable from git history if ever needed.

# Gecco

**Gecco** means **Generative Component Compiler**. The name is inspired by the
gecko: flexible and adaptable across frontend technologies.

Today, Gecco provides a working design token compiler and CLI: a Rust engine (Cargo workspace) that
ingests design tokens (DTCG JSON/YAML, Figma variables, generated scales) and
renders them to CSS, SCSS, JavaScript, JSON, versioned manifests, and
Storybook specimens — plus a set of TypeScript packages that consume that
output (a project scaffolder and shared Storybook addons).

The token build follows **hexagonal architecture (ports & adapters)**:
`application-tokens::build::build_project` coordinates configured sources,
generation, domain processing and artifact delivery through injected contracts.
The two engines compose their own adapters; the CLI presents events. Cargo tests enforce dependency
rules. Validation, conversion, standalone generation and cleanup also use
application use cases; initialization stays outer scaffolding. Component
generation is experimental and consumes the compiled token catalog. See [ADR 0010](docs/decisions/0010-engine-assembly.md)
and the [runtime overview](nodejs/apps/docs-developer/src/content/docs/architecture/overview.mdx).

## Naming and migration

The CLI is `gecco`, project configuration is `gecco.config.yaml`, and the
package names are `@raynd/gecco-engine`, `@raynd/gecco-create` and
`@raynd/gecco-storybook-addons`. Branding stays at this distribution boundary.
Internal Rust crates use role-based names such as `domain-tokens` and
`adapter-render-css` and are not published independently. Component CSS uses
`--button-*` properties and the `tokens` / `components` cascade layers.
Manifests expose `generatorVersion`; custom token metadata uses the existing
`$extensions.ds` namespace. Viewport globals use `currentViewport*`.
Update imports, scripts and consumers together; this unreleased refactor does
not add compatibility aliases or configurable naming layers. Future product
renames should not change these internal names or data contracts.

The GitHub repository is [`raynd/gecco`](https://github.com/raynd/gecco).
The source migration does not publish packages or replace existing release
assets. The migration keeps the package names and binary archive conventions
from `v4.0.3`. A future release must publish matching launcher and native
binary versions. Existing Figma file IDs and collection names are unchanged.

## Tech stack

| Area                | Stack                                                           |
| ------------------- | --------------------------------------------------------------- |
| CLI engine          | Rust (Cargo workspace, 2021 edition)                            |
| TypeScript packages | pnpm workspaces, TypeScript, Biome (per-package lint configs)   |
| Docs (both apps)    | Astro + Starlight                                               |
| Storybook examples  | Storybook, Vite, React                                          |
| CI                  | GitHub Actions (Rust tests, TS lint/build, Storybook builds ×3) |
| API reference       | rustdoc, generated on demand                                    |

## Repository layout

```text
rust/apps/gecco-cli/src/adapters/inbound/     # CLI commands and presentation
rust/engines/design-token-engine/crates/       # domain, use cases, ports, adapters, composition-tokens
rust/engines/ui-component-generator/crates/    # domain, use cases, adapters, composition-components
rust/contracts/                           # catalog wire types and artifact ports
contracts/                                # language-neutral component specification
rust/infrastructure/filesystem-artifacts/      # shared filesystem implementation
nodejs/packages/                      # npm launcher, scaffolder, Storybook addon, 8 scales
nodejs/apps/                          # private docs sites and standalone Button sandbox
docs/                                     # architecture, decisions and specifications
examples/                                 # independent DTCG, Figma and modular-scale Storybooks
schemas/                                  # public project and manifest schemas
scripts/                                  # development and release tools
```

The CLI commands drive the engines. Each engine calls the readers in
`crates/adapters/outbound/sources/` and the renderers or writers in
`crates/adapters/outbound/outputs/`. See the [repository map](docs/architecture/repository-structure.md), [dependency graphs](docs/architecture/dependency-architecture.md), [technology migration matrix](docs/architecture/technology-migration.md) and [verification record](docs/architecture/technology-verification.md).

## Getting started

Requires **Node ≥24**, **pnpm ≥10.29**, and a stable **Rust** toolchain.
The Git root is not a package-manager workspace. From there, use:

```bash
pnpm --dir nodejs install --frozen-lockfile
pnpm --dir nodejs build       # native release CLI, npm scaffolder and Storybook addon
pnpm --dir nodejs cli --help
cargo test --manifest-path rust/Cargo.toml --locked --workspace
```

Try it against an example:

```bash
cd examples/storybook-dtcg
pnpm install
../../rust/target/release/gecco build
pnpm build-storybook
```

### Environment variables

Copy `.env.example` to `.env` (gitignored) and fill in real values — `gecco`
auto-loads `.env` at startup (searched in the current directory and its
ancestors), without ever overriding a variable already set in the
environment (CI secrets always win). Currently used for `FIGMA_PAT` (see
[the Figma adapter docs](nodejs/apps/docs-consumer/src/content/docs/adapters/figma.mdx)
for setup/rotation).

## Documentation

Documentation is split by audience — see
[ADR 0001](nodejs/apps/docs-developer/src/content/docs/decisions/0001-two-documentation-apps.mdx)
for why:

- **[Consumer docs](nodejs/apps/docs-consumer/)** (`@raynd/gecco-docs-consumer`) — install,
  configure, author tokens, use renderers. _"How do I use Gecco?"_
  ```bash
  pnpm --dir nodejs --filter @raynd/gecco-docs-consumer dev
  ```
- **[Developer docs](nodejs/apps/docs-developer/)** (`@raynd/gecco-docs-developer`) —
  hexagonal architecture, crate structure, ADRs, contributing guide, and a
  generated Rust API reference. _"How does Gecco work, and why?"_
  ```bash
  pnpm --dir nodejs --filter @raynd/gecco-docs-developer run rustdoc       # cargo doc --workspace
  pnpm --dir nodejs --filter @raynd/gecco-docs-developer dev                # served at /rustdoc/
  ```

Rustdoc output is never copied into the repo — `rustdoc:link` symlinks
`nodejs/apps/docs-developer/public/rustdoc` straight at `rust/target/doc`, so
it's always in sync with the last `cargo doc` run.

## AI-driven development

This repo is built with AI coding agents in the loop. Repository-wide
instructions live in [`.github/copilot-instructions.md`](.github/copilot-instructions.md);
task-specific agent skills live in [`.github/skills/`](.github/skills/).
Additional context is available in [`.github/agent-context/`](.github/agent-context/):

| File                                                               | Read for                                                 |
| ------------------------------------------------------------------ | -------------------------------------------------------- |
| [`context.md`](.github/agent-context/context.md)                   | Repo map, architecture, validation commands and pitfalls |
| [`codebase-summary.md`](.github/agent-context/codebase-summary.md) | Detailed architecture and crate map                      |
| [`skills.md`](.github/agent-context/skills.md)                     | Role-based principles                                    |
| [`active-task.md`](.github/agent-context/active-task.md)           | Current focus and backlog                                |

Longer-form human strategy/vision (not meant for every prompt) lives in
[`.notes/`](.notes/) instead, kept separate so agent context stays small.

**Best practice when prompting an LLM against this repo:** point it at
`.github/agent-context/context.md` (and `codebase-summary.md` for anything architectural)
before asking for a change, keep those files updated whenever an
architecturally relevant decision is made, and prefer small, verifiable
steps (build/test after each change) over large speculative diffs — this
keeps agent-authored changes reviewable and consistent with the rest of the
codebase.

### `code2prompt` — auditing what an LLM would see

[`code2prompt`](https://github.com/mufeedvh/code2prompt) ([docs](https://code2prompt.dev))
turns a folder into a single LLM-ready prompt (with an optional file tree,
line numbers, and token count), and can also render just a **token map** —
a per-directory breakdown of how many tokens a scan would cost. It's useful
here to sanity-check that a `.github/agent-context/` doc still matches reality, or to
gauge how much context a given crate/package would burn before pasting it
into a model.

```bash
brew install code2prompt   # or: cargo install code2prompt

# Visualize where the tokens are before dumping anything into context
code2prompt --token-map rust

# Build a lightweight structural prompt (signatures/manifests only, no bodies)
code2prompt -i "**/Cargo.toml" -i "**/lib.rs" --full-directory-tree \
  rust -O /tmp/gecco-rust-tree.md

# Full prompt for a single crate, ready to paste into a chat
code2prompt rust/engines/design-token-engine/crates/domain-tokens -O -
```

## Workspace scripts

Run from `nodejs/`, or prefix the script with `pnpm --dir nodejs` from the Git root:

| Command                   | Does                                                                                                                                           |
| ------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `pnpm build`              | Builds the CLI, scaffolder, and Storybook addons                                                                                               |
| `pnpm lint`               | Biome (root) + every package's own lint script + workflow YAML                                                                                 |
| `pnpm lint:workflows`     | Lints `.github/workflows/*.yml` with [actionlint](https://github.com/rhysd/actionlint) (skips locally if not installed; always enforced in CI) |
| `pnpm typecheck:examples` | Type checks the three Storybooks and the research sandbox (skips projects not installed locally; CI installs them) |
| `pnpm test`               | Runs the Rust workspace test suite |
| `pnpm cli <args>`         | Runs the CLI via `cargo run`                                                                                                                   |
| `pnpm release`            | Cuts a release via `scripts/release.mjs`                                                                                                       |

To retry a release, run the **Release** workflow on `main` with the existing
`vX.Y.Z` tag as its `tag` input. Existing release notes are preserved and
binary assets are replaced; package versions already published are skipped.
Other publishing errors fail the workflow. A successful skip confirms only
that the version exists, not that its contents match the current build.

The docs apps, sandbox, scaffolder, Storybook addon and examples each extend
`nodejs/biome.base.json` from their own `biome.json`. The workspace config covers the
remaining files, including the npm launcher and typography distributions.

## Code quality & linting

Each language/ecosystem in this repo is linted with its own native tool —
nothing is funneled through a one-size-fits-all runner. All of the below are
enforced in CI (`.github/workflows/ci.yml` / `release.yml`) and, where
possible, re-run locally as git hooks (`scripts/git-hooks/`) so issues are caught before
a PR even opens.

| Area                           | Tool                                                                                                                                                                 | Where it runs                                                                                                                             |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| TypeScript/JS/JSON/CSS/Astro   | [Biome](https://biomejs.dev) — one shared `nodejs/biome.base.json`, extended by each package's own `biome.json`                                                             | `pnpm lint` (root + every package); `lint-staged` on staged files in the `pre-commit` hook                                                |
| GitHub Actions workflows       | [actionlint](https://github.com/rhysd/actionlint)                                                                                                                    | `pnpm lint:workflows` (`scripts/lint-workflows.sh`, skips locally if not installed); unconditionally in CI via `raven-actions/actionlint` |
| Rust (`rust/` Cargo workspace) | `cargo fmt --all --check`, workspace Clippy, locked tests and native release build | CI `test-rust`; `pnpm test` runs the Rust workspace tests |
| Commit messages                | [commitlint](https://commitlint.js.org) (`@commitlint/config-conventional`, conventional-commit types only, 100-char header limit)                                   | `scripts/git-hooks/commit-msg` hook                                                                                                                  |
| Storybook examples             | `tsc` (`pnpm typecheck` per example)                                                                                                                                 | `pnpm typecheck:examples`; CI `build-storybook*` jobs                                                                                     |

Git hooks (`scripts/git-hooks/`), run non-interactively (`CI=true`) so they behave the
same locally and in CI-like environments without a TTY:

- **`pre-commit`** — Biome via `lint-staged` on staged files, `actionlint` if
  a workflow file is staged, `tsc` on affected standalone projects, and
  `cargo test --workspace`.
- **`commit-msg`** — commitlint against the commit message.
- **`pre-push`** — the full `pnpm lint` (Biome + every package + examples +
  workflows).

## License

MIT

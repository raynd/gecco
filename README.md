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
The CLI composes adapters and presents events; Cargo tests enforce dependency
rules. Validation, conversion, standalone generation and cleanup also use
application use cases; initialization stays outer scaffolding and components
remain a scaffold. See [ADR 0005](docs-developer/src/content/docs/decisions/0005-token-command-use-cases.mdx)
and the [runtime overview](docs-developer/src/content/docs/architecture/overview.mdx).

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
assets. Before distribution, publish the renamed packages and matching binary
assets, and deploy the documentation sites. Existing Figma file IDs and domain
collection names are unchanged; rename any branded Figma file titles separately.

## Tech stack

| Area                | Stack                                                           |
| ------------------- | --------------------------------------------------------------- |
| CLI engine          | Rust (Cargo workspace, 2021 edition)                            |
| TypeScript packages | pnpm workspaces, TypeScript, Biome (per-package lint configs)   |
| Docs (both apps)    | Astro + Starlight                                               |
| Storybook examples  | Storybook 8/9, Vite, React                                      |
| CI                  | GitHub Actions (Rust tests, TS lint/build, Storybook builds ×3) |
| API reference       | rustdoc, generated on demand                                    |

## Repository layout

```text
apps/gecco-cli/                   # executable and composition root
  src/adapters/inbound/            # CLI commands
  src/composition/                 # real adapters wired to engine ports
engines/design-token-engine/       # DTCG processing and outputs
  domain/   application/           # application/src/ports/{inbound,outbound}.rs
  ports/outbound/                  # token-parser and token-output crates
  adapters/outbound/               # file, Figma, scale, renderers
engines/ui-component-generator/    # spec validation and component compilation
  domain/   application/           # application/src/ports/{inbound,outbound}.rs
  adapters/outbound/               # component spec, token catalog, CSS and targets
  examples/button/
contracts/                         # token-catalog, component-spec, artifact-ports
infrastructure/filesystem-artifacts/ # shared implementation of artifact ports
integrations/storybook/            # optional npm integration
packages/                          # npm CLI distribution, scaffolder, typography presets

examples/
├── storybook-dtcg/            # hand-authored file/resolver token pipeline
├── storybook-figma/           # live Figma Variables API adapter
└── storybook-modular-scale/   # generated modular-scale tokens

docs-consumer/    # Astro Starlight — how to use Gecco (install, config, tokens)
docs-developer/   # Astro Starlight — how Gecco works (architecture, ADRs, rustdoc)

schemas/    # JSON Schemas for config, scales, typography, viewports
scripts/    # release automation
```

See [`docs-developer/.../architecture/crates.mdx`](docs-developer/src/content/docs/architecture/crates.mdx)
for the full crate dependency graph and naming convention
(`<layer>-<role>-<subject>`).

## Getting started

Requires **Node ≥24**, **pnpm ≥10.29**, and a stable **Rust** toolchain.

```bash
pnpm install                 # installs all TypeScript workspaces
cargo build --workspace \
  --manifest-path Cargo.toml   # builds the CLI

pnpm cli -- --help            # run the CLI via cargo (dev loop)
cargo test --workspace --manifest-path Cargo.toml
```

Try it against an example:

```bash
cd examples/storybook-dtcg
pnpm install
../../packages/gecco-engine/target/release/gecco build   # or debug/ if not --release
pnpm build-storybook
```

### Environment variables

Copy `.env.example` to `.env` (gitignored) and fill in real values — `gecco`
auto-loads `.env` at startup (searched in the current directory and its
ancestors), without ever overriding a variable already set in the
environment (CI secrets always win). Currently used for `FIGMA_PAT` (see
[the Figma adapter docs](docs-consumer/src/content/docs/adapters/figma.mdx)
for setup/rotation).

## Documentation

Documentation is split by audience — see
[ADR 0001](docs-developer/src/content/docs/decisions/0001-two-documentation-apps.mdx)
for why:

- **[Consumer docs](docs-consumer/)** (`@raynd/gecco-docs-consumer`) — install,
  configure, author tokens, use renderers. _"How do I use Gecco?"_
  ```bash
  pnpm --filter @raynd/gecco-docs-consumer dev
  ```
- **[Developer docs](docs-developer/)** (`@raynd/gecco-docs-developer`) —
  hexagonal architecture, crate structure, ADRs, contributing guide, and a
  generated Rust API reference. _"How does Gecco work, and why?"_
  ```bash
  pnpm --filter @raynd/gecco-docs-developer run rustdoc       # cargo doc --workspace
  pnpm --filter @raynd/gecco-docs-developer dev                # served at /rustdoc/
  ```

Rustdoc output is never copied into the repo — `rustdoc:link` symlinks
`docs-developer/public/rustdoc` straight at `packages/gecco-engine/target/doc`, so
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
code2prompt --token-map packages/gecco-engine

# Build a lightweight structural prompt (signatures/manifests only, no bodies)
code2prompt -i "**/Cargo.toml" -i "**/lib.rs" --full-directory-tree \
  packages/gecco-engine -O /tmp/gecco-cli-tree.md

# Full prompt for a single crate, ready to paste into a chat
code2prompt engines/design-token-engine/domain -O -
```

## Workspace scripts

Run from the repo root:

| Command                   | Does                                                                                                                                           |
| ------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `pnpm build`              | Builds the CLI, scaffolder, and Storybook addons                                                                                               |
| `pnpm lint`               | Biome (root) + every package's own lint script + workflow YAML                                                                                 |
| `pnpm lint:workflows`     | Lints `.github/workflows/*.yml` with [actionlint](https://github.com/rhysd/actionlint) (skips locally if not installed; always enforced in CI) |
| `pnpm typecheck:examples` | Type checks all 3 Storybook examples (skips any not `pnpm install`-ed locally; always enforced in CI)                                          |
| `pnpm test`               | Runs the Rust CLI test suite                                                                                                                   |
| `pnpm cli -- <args>`      | Runs the CLI via `cargo run`                                                                                                                   |
| `pnpm release`            | Cuts a release via `scripts/release.mjs`                                                                                                       |

To retry a release, run the **Release** workflow on `main` with the existing
`vX.Y.Z` tag as its `tag` input. Existing release notes are preserved and
binary assets are replaced; package versions already published are skipped.
Other publishing errors fail the workflow. A successful skip confirms only
that the version exists, not that its contents match the current build.

Each TypeScript package (`docs-consumer`, `docs-developer`, `gecco-create`,
`gecco-storybook-addons`, and every example) owns its **own** `biome.json`
extending the shared `biome.base.json` — the root Biome config only lints
root-level files and delegates the rest, so no package fights over one shared
linter config.

## Code quality & linting

Each language/ecosystem in this repo is linted with its own native tool —
nothing is funneled through a one-size-fits-all runner. All of the below are
enforced in CI (`.github/workflows/ci.yml` / `release.yml`) and, where
possible, re-run locally as git hooks (`.husky/`) so issues are caught before
a PR even opens.

| Area                           | Tool                                                                                                                                                                 | Where it runs                                                                                                                             |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| TypeScript/JS/JSON/CSS/Astro   | [Biome](https://biomejs.dev) — one shared `biome.base.json`, extended by each package's own `biome.json`                                                             | `pnpm lint` (root + every package); `lint-staged` on staged files in the `pre-commit` hook                                                |
| GitHub Actions workflows       | [actionlint](https://github.com/rhysd/actionlint)                                                                                                                    | `pnpm lint:workflows` (`scripts/lint-workflows.sh`, skips locally if not installed); unconditionally in CI via `raven-actions/actionlint` |
| Rust (`packages/gecco-engine`) | Stable toolchain (`dtolnay/rust-toolchain@stable`); `cargo test --workspace` + `cargo build --release` in CI. No `clippy`/`rustfmt` step is wired in yet — see below | `pnpm test` (`cargo test --workspace`); CI `test-rust` job                                                                                |
| Commit messages                | [commitlint](https://commitlint.js.org) (`@commitlint/config-conventional`, conventional-commit types only, 100-char header limit)                                   | `.husky/commit-msg` hook                                                                                                                  |
| Storybook examples             | `tsc` (`pnpm typecheck` per example)                                                                                                                                 | `pnpm typecheck:examples`; CI `build-storybook*` jobs                                                                                     |

Git hooks (`.husky/`), run non-interactively (`CI=true`) so they behave the
same locally and in CI-like environments without a TTY:

- **`pre-commit`** — Biome via `lint-staged` on staged files, `actionlint` if
  a workflow file is staged, `tsc` on any touched Storybook example, and
  `cargo test --workspace`.
- **`commit-msg`** — commitlint against the commit message.
- **`pre-push`** — the full `pnpm lint` (Biome + every package + examples +
  workflows).

**Known gap:** Rust currently has no `clippy` or `rustfmt --check` step in CI
or the hooks — only `cargo test`/`cargo build`. Worth adding if stricter Rust
style/lint enforcement becomes a priority.

## License

MIT

# Artx

Artx is a design token compiler and CLI: a Rust engine (Cargo workspace) that
ingests design tokens (DTCG JSON/YAML, Figma variables, generated scales) and
renders them to CSS, SCSS, JavaScript, JSON, versioned manifests, and
Storybook specimens — plus a set of TypeScript packages that consume that
output (a project scaffolder and shared Storybook addons).

The engine is built on **hexagonal architecture (ports & adapters)**: pure
domain logic never talks to a file, an HTTP API, or a specific output format
directly — everything crosses a port trait, so new input sources and output
renderers are additive, not invasive.

## Tech stack

| Area | Stack |
|---|---|
| CLI engine | Rust (Cargo workspace, 2021 edition) |
| TypeScript packages | pnpm workspaces, TypeScript, Biome (per-package lint configs) |
| Docs (both apps) | Astro + Starlight |
| Storybook examples | Storybook 8/9, Vite, React |
| CI | GitHub Actions (Rust tests, TS lint/build, Storybook builds ×3) |
| API reference | rustdoc, generated on demand |

## Repository layout

```text
packages/
├── artx-cli/                # Rust CLI engine — the core product
│   └── crates/
│       ├── domain/          # tokens, components — pure business logic
│       ├── ports/           # inbound/outbound trait contracts
│       ├── adapters/        # Figma, file, scale, and every renderer
│       └── cli/             # composition root, command handlers, config
├── artx-create/              # `pnpm dlx @raynd/artx-create` project scaffolder
├── artx-storybook-addons/     # shared, manifest-driven Storybook specimens
└── artx-typography/scales/*   # modular-scale presets

examples/
├── storybook-dtcg/            # hand-authored file/resolver token pipeline
├── storybook-figma/           # live Figma Variables API adapter
└── storybook-modular-scale/   # generated modular-scale tokens

docs-consumer/    # Astro Starlight — how to use Artx (install, config, tokens)
docs-developer/   # Astro Starlight — how Artx works (architecture, ADRs, rustdoc)

schemas/    # JSON Schemas for config, scales, typography, breakpoints
scripts/    # release automation
```

See [`docs-developer/.../architecture/crates.mdx`](docs-developer/src/content/docs/architecture/crates.mdx)
for the full crate dependency graph and naming convention
(`artx-<layer>-<role>-<subject>`).

## Getting started

Requires **Node ≥24**, **pnpm ≥10.29**, and a stable **Rust** toolchain.

```bash
pnpm install                 # installs all TypeScript workspaces
cargo build --workspace \
  --manifest-path packages/artx-cli/Cargo.toml   # builds the CLI

pnpm cli -- --help            # run the CLI via cargo (dev loop)
cargo test --workspace --manifest-path packages/artx-cli/Cargo.toml
```

Try it against an example:

```bash
cd examples/storybook-dtcg
pnpm install
../../packages/artx-cli/target/release/artx build   # or debug/ if not --release
pnpm build-storybook
```

## Documentation

Documentation is split by audience — see
[ADR 0001](docs-developer/src/content/docs/decisions/0001-two-documentation-apps.mdx)
for why:

- **[Consumer docs](docs-consumer/)** (`@raynd/artx-docs-consumer`) — install,
  configure, author tokens, use renderers. *"How do I use Artx?"*
  ```bash
  pnpm --filter @raynd/artx-docs-consumer dev
  ```
- **[Developer docs](docs-developer/)** (`@raynd/artx-docs-developer`) —
  hexagonal architecture, crate structure, ADRs, contributing guide, and a
  generated Rust API reference. *"How does Artx work, and why?"*
  ```bash
  pnpm --filter @raynd/artx-docs-developer run rustdoc       # cargo doc --workspace
  pnpm --filter @raynd/artx-docs-developer dev                # served at /rustdoc/
  ```

Rustdoc output is never copied into the repo — `rustdoc:link` symlinks
`docs-developer/public/rustdoc` straight at `packages/artx-cli/target/doc`, so
it's always in sync with the last `cargo doc` run.

## Workspace scripts

Run from the repo root:

| Command | Does |
|---|---|
| `pnpm build` | Builds the CLI, scaffolder, and Storybook addons |
| `pnpm lint` | Biome (root) + every package's own lint script |
| `pnpm test` | Runs the Rust CLI test suite |
| `pnpm cli -- <args>` | Runs the CLI via `cargo run` |
| `pnpm release` | Cuts a release via `scripts/release.mjs` |

Each TypeScript package (`docs-consumer`, `docs-developer`, `artx-create`,
`artx-storybook-addons`, and every example) owns its **own** `biome.json`
extending the shared `biome.base.json` — the root Biome config only lints
root-level files and delegates the rest, so no package fights over one shared
linter config.

## License

MIT


# @raynd/gecco-docs-developer

Engineering documentation for Gecco contributors: architecture, ADRs,
contributing guides, and a generated Rust API reference. This is the
counterpart to [`docs-consumer`](../docs-consumer) — see
[ADR 0001](src/content/docs/decisions/0001-two-documentation-apps.mdx) for
why the docs are split into two apps.

## Commands

| Command | Action |
| :--- | :--- |
| `pnpm install` | Installs dependencies |
| `pnpm dev` | Links rustdoc, then starts the dev server at `localhost:4321` |
| `pnpm build` | Generates rustdoc, links it, then builds the static site to `./dist/` |
| `pnpm rustdoc` | Runs `cargo doc --workspace --no-deps` for the CLI workspace |
| `pnpm rustdoc:link` | (Re)creates the `public/rustdoc` symlink into `packages/gecco-engine/target/doc` |
| `pnpm lint` | Runs Biome for this package |

Rustdoc output is never copied into this repo — `public/rustdoc` is a
symlink, so the `/rustdoc/` route always reflects the last `cargo doc` run.

## Structure

```
src/content/docs/
├── architecture/     # hexagonal design, crate structure, viewport model
├── api/              # domain model, ports, naming, error contracts
├── decisions/        # ADRs
├── contributing/      # setup, conventions, testing, rust guide
└── documentation/     # docs taxonomy and page-writing conventions
```

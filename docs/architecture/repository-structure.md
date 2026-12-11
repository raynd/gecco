# Repository structure

`rust/Cargo.toml` describes **one build workspace, not one engine**. Each engine has a separate assembly and application. `nodejs/` owns the pnpm workspace, lockfile and Node-based quality tools; its contents need not run on Node (the docs are static and the Storybook addon runs in the browser).

```text
rust/apps/gecco-cli/                       native executable, raw config, driving adapters, CLI tests
rust/engines/design-token-engine/
  crates/
    composition-tokens/               resolved project inputs, default assembly
    application-tokens/               use cases, inbound/outbound ports, behavioral and policy tests
    domain-tokens/                    token model, aliases, viewports, handlers, scales
    ports/outbound/{token-parser,token-output}/  payload parser, renderer and materialization contracts
    adapters/outbound/sources/        tokens-file, tokens-figma, tokens-scale
    adapters/outbound/outputs/
      render-{css,scss,js,json}/      format renderers
      render-{colors,layout-stage,spacing,typography}/  domain-specific renderers
      render-{manifest,storybook,token-catalog}/        consumer artifacts
      render-dtcg/                    materializes sources for re-ingestion
  examples/component-tokens/          actual Button and Input design values
rust/engines/ui-component-generator/
  crates/
    composition-components/           default component assembly
    application-components/           compilation, lowering, ports and tests
    domain-components/                spec, invariants, target-independent IR
    adapters/outbound/sources/        components-json, token-catalog-source
    adapters/outbound/outputs/
      render-{react,hbs,native-html}/ selectable component targets
      render-component-css/           companion CSS shared by the targets
  examples/button/                    reference component specification
rust/contracts/{artifact-ports,token-catalog}/  shared Rust traits and versioned catalog model
contracts/component-spec/             exported language-neutral JSON Schema
schemas/                              public config, token input and artifact manifest schemas
rust/infrastructure/filesystem-artifacts/  implementation of shared artifact I/O
nodejs/packages/
  gecco-engine/                       npm launcher and native binary installer
  gecco-create/                       npm project scaffolder and templates
  gecco-storybook-addons/             shared Storybook specimen implementation
  gecco-typography/scales/            eight separately distributable presets
nodejs/apps/{docs-consumer,docs-developer}/  independent private Starlight sites
nodejs/apps/components-sandbox/   independent Vite prototype, not generated output
docs/{architecture,decisions,specifications}/  repository references and migration decisions
examples/                             standalone DTCG, Figma and modular-scale Storybooks
scripts/                              release, package, example and architecture checks
scripts/git-hooks/                    Git policy for both stacks
rust/{Cargo.toml,Cargo.lock}          Rust workspace and its resolution
nodejs/{package.json,pnpm-workspace.yaml,pnpm-lock.yaml}  pnpm workspace and its resolution
```

Engine adapter directory names omit the `adapter-` prefix; Cargo packages keep
it. For example, `cargo test -p adapter-render-css` selects the crate at
`rust/engines/design-token-engine/crates/adapters/outbound/outputs/render-css`.
The CLI owns the inbound command adapters; see [ADR 0011](../decisions/0011-port-and-adapter-directions.md).

Cargo builds into `rust/target/`. Run Cargo from `rust/` and pnpm from `nodejs/`; the Git root has no forwarding manifests. The wrapper ships its launcher and installer, not Cargo sources or a build cache. `.github` owns CI, releases and contributor guidance. Installing the Node workspace configures Husky to run `scripts/git-hooks/` from the Git root. `.notes` is design history; `.zed` contains editor settings. The published addon **is** the Storybook integration, so there is no second `integrations/` tree.

`git ls-files` is the source inventory. `target/`, `node_modules/`, built documentation, Storybooks and rustdoc are disposable outputs. Tracked materialized Figma data and versioned schemas are intentional inputs/contracts. See the [migration matrix](technology-migration.md) for every source and destination, the [dependency graph](dependency-architecture.md) for actual edges, and the [verification record](technology-verification.md) for checks and limitations.

# 0010: Own the executable engine assemblies, not just their registries

The paths below are historical. The [technology migration](../architecture/technology-migration.md)
relocated those owners without changing the engine dependency directions.

The v4.0.3 workspace already separated engine code physically, but its CLI
constructed file, Figma and scale adapters and composed the validation and
build plans. A second private preset crate had no consumers and duplicated the
scale generator. See the [pre-move inventory](../architecture/migration-matrix.md).

Keep one Cargo workspace and lockfile. Place existing crates under their
engine's `crates/<package-name>`; retain separate target renderers because
their dependencies and output contracts differ. Consolidate only the redundant
preset crate. Move configured assembly to the composition crates. The CLI
owns raw config discovery, parsing, path resolution and presentation, not
adapter selection. Dev-only parity tests may construct individual adapters.

Retain `port-artifacts` and its filesystem implementation outside the engines:
both engines deliver files, but neither application should know how. Token
production and catalog projection belong to the token engine; the versioned
wire types are shared, not the token domain. The published `/schemas/` URLs
must remain usable, so keep their canonical files there. Generate the
component-specification schema from the Rust model; do not copy it.

Use the published Storybook package as the only owner of the addon. Keep the
eight scale packages' distinct names and export maps. Keep two private docs
sites under `docs/`, not two published packages. Examples remain independent
consumers with their own lockfiles. Do not introduce workspace dependencies
or a future engine merely to populate a directory.

## Retirements and compatibility

- Remove `adapter-tokens-preset`: no workspace consumers, no crates.io release,
  and the active generator contained its public operations and tests. The
  canonical scale rules now live in `domain_tokens::scale`; the remaining
  `adapter-tokens-scale` only generates/delivers source files and supplies the
  standalone demo. Its unused `TokenSource::parse` shim ignored its payload
  and was never a selectable project source.
- Remove the CLI library's `container`/`commands` aliases, `select_domains`
  wrapper, concrete renderer re-exports and `domain-renderers` feature. These
  were workspace Rust helpers, not published npm interfaces or CLI flags.
  Call `TokenEngine`/`ComponentEngine` for a configured library workflow, or
  call the corresponding application use case for custom adapter injection.
- Remove `TokenSink`, `TokenPublish` and `TokenReport`: private declarations
  with neither implementations nor callers. No token persistence, publishing or
  reporting command used them. Actual artifact delivery continues via `FileSink`.
- Preserve independent JSON and YAML syntax parsing and their error contexts;
  share the DTCG tree traversal and typed value decoding. The file adapter's
  unused `ParseError` enum was never returned. Its removal does not change the
  contextual errors that callers receive. Drop the unused `TokenRegistry`
  aliases `by_type` and `by_prefix`; `tokens_by_type` and `tokens_by_prefix`
  are the authoritative query methods.
- Keep qualified renderer registrations available through `RendererRegistry`.
  They delegate syntax rather than duplicating rendering. For example, the
  existing `colors|scss` adapter writes SCSS under `css/`, whereas the bare
  `scss` adapter uses `scss/`. Silently switching CLI builds to qualified
  selection during this migration would move consumers' output files.
- Preserve config syntax and option aliases, output locations, npm names and
  entry points, the public schema paths, and the CLI binary name. The binary
  target directory can change only when the launcher, release packaging and
  standalone example scripts change together. Keep the existing wire version
  until an intentionally incompatible catalog or specification is introduced.
- The reference Button's static size groups use `button-sm`, `button-md` and
  `button-lg` instead of `button.sm`, `button.md` and `button.lg` for spacing
  and typography. Rebuild the **example** catalog with its matching spec:
  older hand-built reference catalogs lack these keys and the border-width
  binding. The general catalog and component-spec formats did not change.

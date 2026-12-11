# Gecco CLI

`src/main.rs` parses arguments. `src/adapters/inbound/` turns commands into
engine requests and presents results. Each command calls the appropriate
`composition-tokens` or `composition-components` API; the CLI does not select
concrete adapters. `tests/` exercises the executable, including the
token catalog handoff. Run `cargo run -p gecco-cli -- --help` from the root.

# Gecco CLI

`src/main.rs` parses arguments. `src/adapters/inbound/` turns commands into
engine requests and presents results. `src/composition/` selects and wires the
concrete adapters. Library callers can supply different adapters without using
Clap or reading a CLI config. `tests/` exercises the executable, including the
token catalog handoff. Run `cargo run -p gecco-cli -- --help` from the root.

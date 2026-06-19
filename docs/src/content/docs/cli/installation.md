---
title: Installation
description: Install the Artx CLI from source or npm.
---

## Prerequisites

- [Rust](https://rustup.rs/) >= 1.70

## From Source

### Build

```sh
cd packages/generator
cargo build --release
```

### Run Directly

```sh
cargo run --bin artx -- --help
cargo run --bin artx -- typo validate
cargo run --bin artx -- typo build --format css
```

### Install Globally

```sh
cargo install --path crates/cli
```

This places the `artx` binary in `~/.cargo/bin/`. Ensure this directory is in your `PATH`:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
```

### Verify

```sh
artx --help
```

## From npm (Coming Soon)

```sh
# npm
npm install -D @artx/generator

# pnpm
pnpm add -D @artx/generator

# yarn
yarn add -D @artx/generator
```

The npm package includes a postinstall script that:
1. Downloads a prebuilt binary (if available for your platform)
2. Falls back to building from source (requires Rust)

## Development

### Run Tests

```sh
cd packages/generator
cargo test
```

### Check for Errors

```sh
cargo clippy
```

### Format Code

```sh
cargo fmt
```

### Rebuild After Changes

```sh
cargo build
# or
cargo install --path crates/cli
```

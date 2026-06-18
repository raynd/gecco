---
title: Generator CLI
description: Nova CLI for design token generation.
---

The Nova generator (`@nova/generator`) is a Rust-powered CLI that computes design tokens from DTCG-compliant YAML and outputs CSS, SCSS, JS, and JSON.

## Why Rust?

- **Fast** — Computes thousands of tokens instantly
- **Single binary** — No runtime dependencies
- **Type-safe** — Catches errors at parse time
- **Cross-platform** — macOS, Linux, Windows

## Architecture

Nova uses hexagonal architecture:

```
┌─────────────────┐     ┌───────────────────┐     ┌──────────────────┐
│  Source         │     │  Domain           │     │  Renderers       │
│  (YAML Config)  │────▶│  (Compute Engine) │────▶│  (CSS/SCSS/JS)   │
└─────────────────┘     └───────────────────┘     └──────────────────┘
   TokenSource              Pure Logic              TokenRenderer
```

The domain contains pure computation logic. Adapters handle all I/O.

## Crate Structure

```
packages/generator/crates/
├── generator-core/       # Domain + Ports (the hexagon)
│   └── src/
│       ├── domain/       # Pure logic
│       └── ports/        # Trait contracts
├── adapter-yaml/         # Source: DTCG YAML
├── adapter-css/          # Renderer: CSS
├── adapter-scss/         # Renderer: SCSS
├── adapter-js/           # Renderer: JavaScript
├── adapter-json/         # Renderer: JSON
└── cli/                  # Composition root
```

## Quick Reference

```sh
# Build the CLI
cd packages/generator && cargo build

# Validate configuration
cargo run --bin nova -- typo validate

# Generate tokens
cargo run --bin nova -- typo build --format css
cargo run --bin nova -- typo build --format scss
cargo run --bin nova -- typo build --format js
cargo run --bin nova -- typo build --format json

# Preview output
cargo run --bin nova -- typo build --dry-run

# Run tests
cargo test
```

## Next Steps

- [Installation](/cli/installation) — Build and install the CLI
- [Configuration](/cli/configuration) — Configure `nova.config.yaml`
- [Commands](/cli/commands) — Full command reference

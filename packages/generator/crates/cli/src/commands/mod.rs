//! Command modules for each domain.
//!
//! Each domain (typography, colors, spacing) has its own command module that:
//!
//! - Defines CLI subcommands via clap
//! - Handles domain-specific configuration
//! - Executes the hexagonal flow: source → domain → renderer
//!
//! # Adding a New Domain
//!
//! 1. Create `commands/colors.rs` with `ColorsCommand` enum
//! 2. Add `pub mod colors;` here
//! 3. Add `Command::Colors` variant in `main.rs`

pub mod typo;

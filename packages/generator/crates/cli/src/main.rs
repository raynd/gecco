//! Artx CLI — Design system token generator.
//!
//! This is the composition root that wires together:
//!
//! - Source adapters (YAML, future Figma)
//! - Domain computation (typography, future colors/spacing)
//! - Renderer adapters (CSS, SCSS, JS, JSON)
//!
//! # Architecture
//!
//! The CLI follows hexagonal architecture principles:
//!
//! ```text
//! ┌─────────────────┐     ┌───────────────────┐     ┌──────────────────┐
//! │  Source Adapter │────▶│      Domain       │────▶│ Renderer Adapter │
//! │  (adapter_yaml) │     │  (generator_core) │     │  (adapter_css)   │
//! └─────────────────┘     └───────────────────┘     └──────────────────┘
//! ```
//!
//! # Exit Codes
//!
//! - `0` — Success
//! - `1` — Error (invalid config, missing files, computation failure)
//!
//! # CI/CD Usage
//!
//! Use `--quiet` / `-q` to suppress success messages in pipelines.

mod commands;
mod output;
mod workspace;

use std::process::ExitCode;

use clap::Parser;

use commands::typo::TypoCommand;

/// Artx — Design system CLI for token generation.
#[derive(Parser)]
#[command(
    name = "artx",
    version,
    about = "Artx — Design system CLI for token generation",
    long_about = "Generate design tokens (CSS, SCSS, JS, JSON) from DTCG-compliant YAML configuration.\n\n\
                  Part of the Artx design system — hexagonal architecture with Rust CLI."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// Top-level commands (one per domain).
#[derive(clap::Subcommand)]
enum Command {
    /// Typography token generation
    #[command(alias = "typography")]
    Typo {
        #[command(subcommand)]
        action: TypoCommand,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {:#}", e);
            ExitCode::FAILURE
        }
    }
}

/// Main entry point that can return errors.
fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let workspace = workspace::load();

    match cli.command {
        Command::Typo { action } => {
            let defaults = workspace.as_ref().and_then(|w| w.typo.as_ref());
            commands::typo::execute(action, defaults)
        }
    }
}

//! Gecco CLI — Design system token generator.
//!
//! # Commands
//!
//! ```sh
//! gecco init                      # Initialize new project
//! gecco build                     # Build all domains
//! gecco build typography          # Build specific domain
//! gecco convert colors.yaml       # Convert tokens between formats
//! gecco validate                  # Validate configuration
//! gecco clean                     # Remove generated files
//! ```
//!
//! # Architecture
//!
//! The CLI follows hexagonal architecture principles:
//!
//! ```text
//! ┌─────────────────┐     ┌───────────────────┐     ┌──────────────────┐
//! │  Source Adapter │────▶│      Domain       │────▶│ Renderer Adapter │
//! └─────────────────┘     └───────────────────┘     └──────────────────┘
//! ```

use gecco_cli::{adapters::inbound as commands, config};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

/// Gecco — Generative Component Compiler.
#[derive(Parser)]
#[command(
    name = "gecco",
    version,
    about = "Gecco — Generative Component Compiler",
    long_about = "Generate design tokens (CSS, SCSS, JS, JSON) from YAML configuration.\n\n\
                  Use 'gecco init' to create a new project, or 'gecco build' to generate tokens."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Initialize a new gecco project
    Init {
        /// Target directory (defaults to current directory)
        #[arg(value_name = "DIRECTORY")]
        directory: Option<PathBuf>,

        /// Template to use
        #[arg(short, long, default_value = "default", value_parser = ["default", "minimal"])]
        template: String,

        /// Token prefix
        #[arg(short, long, default_value = "ds")]
        prefix: String,

        /// Overwrite existing files
        #[arg(short, long)]
        force: bool,

        /// Suppress output
        #[arg(short, long)]
        quiet: bool,
    },

    /// Build tokens for one or all domains
    Build {
        /// Specific domain to build (e.g., typography)
        #[arg(value_name = "DOMAIN")]
        domain: Option<String>,

        /// Override output format
        #[arg(short, long, value_parser = ["css", "scss", "js", "json", "manifest", "catalog", "storybook"])]
        format: Option<String>,

        /// Print output instead of writing files
        #[arg(long)]
        dry_run: bool,

        /// Suppress success messages
        #[arg(short, long)]
        quiet: bool,
    },

    /// Convert tokens between formats (JSON, YAML)
    Convert {
        /// Input file path
        #[arg(value_name = "INPUT")]
        input: String,

        /// Output file path (optional)
        #[arg(value_name = "OUTPUT")]
        output: Option<String>,

        /// Output format (json, yaml)
        #[arg(short, long, value_parser = ["json", "yaml"])]
        format: Option<String>,

        /// Print to stdout instead of writing file
        #[arg(long)]
        stdout: bool,

        /// Suppress success messages
        #[arg(short, long)]
        quiet: bool,
    },

    /// Generate tokens from scale presets
    Generate {
        /// Domain to generate (e.g., typography)
        #[arg(value_name = "DOMAIN", default_value = "typography")]
        domain: String,

        /// Output format (json, yaml)
        #[arg(short, long, value_parser = ["json", "yaml"])]
        format: Option<String>,

        /// Print to stdout instead of writing file
        #[arg(long)]
        stdout: bool,

        /// Suppress success messages
        #[arg(short, long)]
        quiet: bool,
    },

    /// Validate configuration
    Validate {
        /// Specific domain to validate
        #[arg(value_name = "DOMAIN")]
        domain: Option<String>,

        /// Suppress success messages
        #[arg(short, long)]
        quiet: bool,
    },

    /// Remove generated output files
    Clean {
        /// Specific domain to clean
        #[arg(value_name = "DOMAIN")]
        domain: Option<String>,

        /// Suppress success messages
        #[arg(short, long)]
        quiet: bool,
    },

    /// Process UI components (validate, resolve tokens, render)
    Component {
        /// Input component specification file
        #[arg(value_name = "INPUT")]
        input: String,

        /// Output directory for generated artifacts (default: dist/components)
        #[arg(short, long, value_name = "DIR")]
        output: Option<String>,

        /// Target to render (react, handlebars, native-html). Omit to validate only.
        #[arg(short, long, value_parser = ["react", "handlebars", "native-html"])]
        target: Option<String>,

        /// Token-catalog file or directory emitted by `gecco build --format catalog`
        #[arg(long = "token-catalog", alias = "tokens", value_name = "PATH")]
        tokens: Option<String>,

        /// Viewport to resolve from responsive token catalogs (defaults to the first viewport)
        #[arg(long, value_name = "VIEWPORT")]
        viewport: Option<String>,

        /// Suppress success messages
        #[arg(short, long)]
        quiet: bool,
    },
}

fn main() -> ExitCode {
    // Best-effort local-dev convenience: load a `.env` file (searched in the
    // current directory and its ancestors) into the process environment,
    // e.g. for `FIGMA_PAT` (see `source.figma.pat_env`). Never overrides a
    // variable that's already set, so CI/production secrets (exported by
    // the shell or injected by CI, e.g. `FIGMA_PAT: ${{ secrets.FIGMA_PAT }}`)
    // always take precedence. Silently does nothing if no `.env` is found —
    // that's the common case and not an error.
    let _ = dotenvy::dotenv();

    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {:#}", e);
            ExitCode::FAILURE
        }
    }
}

/// Runs a command that needs the loaded config (build/validate/clean),
/// loading `gecco.config.yaml` once and dispatching to the command's `execute`.
fn run_configured<F>(action: F) -> anyhow::Result<()>
where
    F: FnOnce(&config::Config) -> anyhow::Result<()>,
{
    let config = config::load()?;
    action(&config)
}

fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Init {
            directory,
            template,
            prefix,
            force,
            quiet,
        } => commands::init::execute(commands::init::InitOptions {
            directory,
            template,
            prefix,
            quiet,
            force,
        }),

        Command::Build {
            domain,
            format,
            dry_run,
            quiet,
        } => run_configured(|config| {
            commands::build::execute(
                &composition_tokens::TokenEngine::default(),
                &config,
                commands::build::BuildOptions {
                    domain,
                    format,
                    dry_run,
                    quiet,
                },
            )
        }),

        Command::Convert {
            input,
            output,
            format,
            stdout,
            quiet,
        } => commands::convert::execute(
            &composition_tokens::TokenEngine::default(),
            commands::convert::ConvertOptions {
                input,
                output,
                format,
                stdout,
                quiet,
            },
        ),

        Command::Generate {
            domain,
            format,
            stdout,
            quiet,
        } => commands::generate::execute(
            &composition_tokens::TokenEngine::default(),
            commands::generate::GenerateOptions {
                domain,
                format,
                stdout,
                quiet,
            },
        ),

        Command::Validate { domain, quiet } => run_configured(|config| {
            commands::validate::execute(
                &composition_tokens::TokenEngine::default(),
                &config,
                commands::validate::ValidateOptions { domain, quiet },
            )
        }),

        Command::Clean { domain, quiet } => run_configured(|config| {
            commands::clean::execute(
                &composition_tokens::TokenEngine::default(),
                &config,
                commands::clean::CleanOptions { domain, quiet },
            )
        }),

        Command::Component {
            input,
            output,
            target,
            tokens,
            viewport,
            quiet,
        } => commands::component::execute(
            &composition_components::ComponentEngine::default(),
            commands::component::ComponentOptions {
                input,
                output,
                target,
                tokens,
                viewport,
                quiet,
            },
        ),
    }
}

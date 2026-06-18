//! Typography domain command handler.
//!
//! Handles `nova typo` subcommands:
//!
//! - `build` — Generate typography tokens
//! - `validate` — Validate configuration
//! - `clean` — Remove generated files
//!
//! # Hexagonal Flow
//!
//! ```text
//! YamlSource → compute_all() → CssRenderer → file output
//! (adapter)    (domain)        (adapter)     (CLI I/O)
//! ```

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Subcommand;

use adapter_yaml::YamlSource;
use generator_core::domain::naming::TokenNaming;
use generator_core::domain::typography::compute::compute_all;
use generator_core::ports::renderer::RenderContext;
use generator_core::ports::source::TokenSource;

use crate::output::{self, OutputFormat};
use crate::workspace::TypoDefaults;

/// Typography subcommands.
#[derive(Subcommand)]
pub enum TypoCommand {
    /// Compute typography tokens and output to a file
    Build {
        /// Path to typography.yaml config
        #[arg(short, long)]
        config: Option<PathBuf>,

        /// Output directory for generated files
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Output format: css, scss, js, json
        #[arg(short, long, default_value = "css")]
        format: String,

        /// Print output to stdout instead of writing files
        #[arg(long)]
        dry_run: bool,

        /// Suppress success messages (CI-friendly)
        #[arg(long, short)]
        quiet: bool,
    },

    /// Validate config without generating output
    Validate {
        /// Path to typography.yaml config
        #[arg(short, long)]
        config: Option<PathBuf>,

        /// Suppress success messages (CI-friendly)
        #[arg(long, short)]
        quiet: bool,
    },

    /// Remove generated output files
    Clean {
        /// Output directory to clean
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Suppress success messages (CI-friendly)
        #[arg(long, short)]
        quiet: bool,
    },
}

/// Executes a typography command.
pub fn execute(command: TypoCommand, defaults: Option<&TypoDefaults>) -> Result<()> {
    match command {
        TypoCommand::Build {
            config,
            output,
            format,
            dry_run,
            quiet,
        } => build(config, output, format, dry_run, quiet, defaults),

        TypoCommand::Validate { config, quiet } => validate(config, quiet, defaults),

        TypoCommand::Clean { output, quiet } => clean(output, quiet, defaults),
    }
}

/// Builds typography tokens.
fn build(
    config_flag: Option<PathBuf>,
    output_flag: Option<PathBuf>,
    format: String,
    dry_run: bool,
    quiet: bool,
    defaults: Option<&TypoDefaults>,
) -> Result<()> {
    let config_path = resolve_path(
        config_flag,
        defaults.and_then(|d| d.config.clone()),
        "typography.yaml",
    );

    let output_dir = resolve_path(
        output_flag,
        defaults.and_then(|d| d.output.clone()),
        "build",
    );

    let prefix = defaults.and_then(|d| d.prefix.as_deref()).unwrap_or("ds");
    let subject = defaults
        .and_then(|d| d.subject.as_deref())
        .unwrap_or("type");
    let filename = defaults
        .and_then(|d| d.filename.as_deref())
        .unwrap_or("tokens");
    let naming = resolve_naming(defaults);

    let source = create_source(config_path, defaults);
    let output_format = OutputFormat::from_str(&format)?;
    let renderer = output::select_renderer(&output_format);

    let input = source.load_typography()?;
    let tokens = compute_all(&input)?;

    let context = RenderContext {
        prefix: prefix.to_string(),
        subject: subject.to_string(),
        viewports: input.viewports.clone(),
        breakpoints: input.breakpoints.clone(),
    };

    let output_str = renderer.render(&tokens, &naming, &context)?;

    if dry_run {
        println!("{}", output_str);
    } else {
        let sub_dir = output_dir.join(renderer.output_subdir());
        fs::create_dir_all(&sub_dir)
            .with_context(|| format!("Failed to create directory: {}", sub_dir.display()))?;

        let out_path = sub_dir.join(format!("{}.{}", filename, renderer.extension()));
        fs::write(&out_path, &output_str)
            .with_context(|| format!("Failed to write file: {}", out_path.display()))?;

        if !quiet {
            println!("✓ Generated {}", out_path.display());
        }
    }

    Ok(())
}

/// Validates typography configuration.
fn validate(
    config_flag: Option<PathBuf>,
    quiet: bool,
    defaults: Option<&TypoDefaults>,
) -> Result<()> {
    let config_path = resolve_path(
        config_flag,
        defaults.and_then(|d| d.config.clone()),
        "typography.yaml",
    );

    let source = create_source(config_path, defaults);
    source.validate()?;

    if !quiet {
        println!("✓ Config is valid");
    }

    Ok(())
}

/// Cleans generated typography files.
fn clean(output_flag: Option<PathBuf>, quiet: bool, defaults: Option<&TypoDefaults>) -> Result<()> {
    let output_dir = resolve_path(
        output_flag,
        defaults.and_then(|d| d.output.clone()),
        "build",
    );

    if output_dir.exists() {
        let display_path = output_dir
            .canonicalize()
            .unwrap_or_else(|_| output_dir.clone());
        fs::remove_dir_all(&output_dir)
            .with_context(|| format!("Failed to remove directory: {}", display_path.display()))?;

        if !quiet {
            println!("✓ Removed {}", display_path.display());
        }
    } else if !quiet {
        println!("Nothing to clean — {} does not exist", output_dir.display());
    }

    Ok(())
}

/// Creates a YAML source adapter with optional scales and breakpoints files.
fn create_source(config_path: PathBuf, defaults: Option<&TypoDefaults>) -> YamlSource {
    let mut source = YamlSource::new(config_path);

    if let Some(scales_path) = defaults.and_then(|d| d.scales.clone()) {
        source = source.with_scales(scales_path);
    }

    if let Some(bp_path) = defaults.and_then(|d| d.breakpoints.clone()) {
        source = source.with_breakpoints(bp_path);
    }

    source
}

/// Resolves a path from CLI flag, workspace config, or fallback.
fn resolve_path(flag: Option<PathBuf>, workspace: Option<PathBuf>, fallback: &str) -> PathBuf {
    flag.or(workspace)
        .unwrap_or_else(|| PathBuf::from(fallback))
}

/// Builds TokenNaming from workspace config or defaults.
fn resolve_naming(defaults: Option<&TypoDefaults>) -> TokenNaming {
    let naming_defaults = defaults.and_then(|d| d.naming.as_ref());

    TokenNaming::new(
        naming_defaults.and_then(|n| n.static_pattern.as_deref()),
        naming_defaults.and_then(|n| n.working_pattern.as_deref()),
    )
}

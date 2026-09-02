//! Clean command — removes generated output files.
//!
//! # Usage
//!
//! ```sh
//! artx clean                     # Clean all domains
//! artx clean typography          # Clean specific domain
//! ```

use std::fs;

use anyhow::{bail, Context, Result};

use crate::config::{Config, DomainConfig};
use crate::output::{self, OutputFormat};

/// Clean command options.
pub struct CleanOptions {
    /// Specific domain to clean (None = all domains)
    pub domain: Option<String>,

    /// Suppress success messages
    pub quiet: bool,
}

/// Executes the clean command.
pub fn execute(config: &Config, options: CleanOptions) -> Result<()> {
    let mut domains_to_clean = super::select_domains(config, &options.domain)?;

    if domains_to_clean.is_empty() {
        bail!("No domains configured in artx.config.yaml");
    }

    // `config.domains` is a HashMap — sort for a deterministic message order.
    domains_to_clean.sort_by(|a, b| a.0.cmp(b.0));

    if !options.quiet {
        let noun = if domains_to_clean.len() == 1 {
            "domain"
        } else {
            "domains"
        };
        println!("Cleaning {} {noun}", domains_to_clean.len());
    }

    for (name, domain) in domains_to_clean {
        clean_domain(name, domain, &options)?;
    }

    if !options.quiet {
        println!("✓ Clean complete");
    }

    Ok(())
}

/// Cleans a single domain's output.
fn clean_domain(name: &str, domain: &DomainConfig, options: &CleanOptions) -> Result<()> {
    if domain.output.paths.is_empty() {
        let output_dir = &domain.output.directory;

        if output_dir.exists() {
            let display_path = output_dir
                .canonicalize()
                .unwrap_or_else(|_| output_dir.clone());

            fs::remove_dir_all(output_dir).with_context(|| {
                format!("Failed to remove directory: {}", display_path.display())
            })?;

            if !options.quiet {
                println!("  ✓ {name} ({})", display_path.display());
            }
        } else if !options.quiet {
            println!("  · {name} — nothing to clean");
        }

        return Ok(());
    }

    let mut cleaned_any = false;

    for format_str in &domain.output.formats {
        let format = OutputFormat::from_str(format_str)?;
        let renderer = output::select_renderer(&format);
        let out_path = domain.output.output_path_for(
            format.as_str(),
            renderer.output_subdir(),
            renderer.extension(),
        );

        if out_path.exists() {
            let display_path = out_path.canonicalize().unwrap_or_else(|_| out_path.clone());
            fs::remove_file(&out_path)
                .with_context(|| format!("Failed to remove file: {}", display_path.display()))?;
            cleaned_any = true;
        }
    }

    if !options.quiet {
        if cleaned_any {
            println!("  ✓ {name}");
        } else {
            println!("  · {name} — nothing to clean");
        }
    }

    Ok(())
}

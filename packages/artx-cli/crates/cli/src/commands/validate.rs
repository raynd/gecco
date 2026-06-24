//! Validate command — validates configuration without generating output.
//!
//! # Usage
//!
//! ```sh
//! artx validate                  # Validate all domains
//! artx validate typography       # Validate specific domain
//! ```

use anyhow::{bail, Context, Result};
use parser::{parse_file_with_source, DtcgAdapter};

use crate::config::{Config, DomainConfig};

/// Validate command options.
pub struct ValidateOptions {
    /// Specific domain to validate (None = all domains)
    pub domain: Option<String>,

    /// Suppress success messages
    pub quiet: bool,
}

/// Executes the validate command.
pub fn execute(config: &Config, options: ValidateOptions) -> Result<()> {
    let domains_to_validate: Vec<(&String, &DomainConfig)> = if let Some(ref name) = options.domain
    {
        match config.domains.get(name) {
            Some(domain) => vec![(name, domain)],
            None => {
                let available: Vec<_> = config.domain_names();
                bail!(
                    "Unknown domain '{}'. Available: {}",
                    name,
                    available.join(", ")
                );
            }
        }
    } else {
        config.domains.iter().collect()
    };

    if domains_to_validate.is_empty() {
        bail!("No domains configured in artx.config.yaml");
    }

    let mut all_valid = true;

    for (name, domain) in domains_to_validate {
        match validate_domain(name, domain) {
            Ok(()) => {
                if !options.quiet {
                    println!("✓ {} is valid", name);
                }
            }
            Err(e) => {
                eprintln!("✗ {} validation failed: {}", name, e);
                all_valid = false;
            }
        }
    }

    if all_valid {
        Ok(())
    } else {
        bail!("One or more domains failed validation")
    }
}

/// Validates a single domain.
fn validate_domain(name: &str, domain: &DomainConfig) -> Result<()> {
    if let Some(ref generate) = domain.generate {
        if generate.strategy != "scale" {
            bail!(
                "Unsupported generation strategy for '{}': {}",
                name,
                generate.strategy
            );
        }
    }

    if domain.generate.is_none() && !domain.source.config.exists() {
        bail!(
            "Source config file not found for '{}': {}",
            name,
            domain.source.config.display()
        );
    }

    if domain.source.config.exists() {
        let source = DtcgAdapter;
        let mut parsed = parse_file_with_source(&source, &domain.source.config)
            .with_context(|| format!("Failed to parse {}", domain.source.config.display()))?;
        parsed
            .resolve_aliases()
            .context("Failed to resolve token references")?;
        parsed
            .evaluate_expressions()
            .context("Failed to evaluate token expressions")?;
    }

    if let Some(ref breakpoints) = domain.source.breakpoints {
        let source = DtcgAdapter;
        let mut parsed = parse_file_with_source(&source, breakpoints)
            .with_context(|| format!("Failed to parse {}", breakpoints.display()))?;
        parsed
            .resolve_aliases()
            .context("Failed to resolve breakpoint references")?;
        parsed
            .evaluate_expressions()
            .context("Failed to evaluate breakpoint expressions")?;
    }

    if let Some(ref scales) = domain.source.scales {
        if !scales.exists() {
            bail!("Scales file not found for '{}': {}", name, scales.display());
        }
    }

    Ok(())
}

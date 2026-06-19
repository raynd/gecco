//! Validate command — validates configuration without generating output.
//!
//! # Usage
//!
//! ```sh
//! artx validate                  # Validate all domains
//! artx validate typography       # Validate specific domain
//! ```

use anyhow::{bail, Result};

use artx_core::ports::source::TokenSource;
use artx_source_yaml::YamlSource;

use crate::config::{Config, DomainConfig, SourceType};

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
    match name {
        "typography" => validate_typography(domain),
        _ => {
            // For unsupported domains, just check that config files exist
            if !domain.source.config.exists() {
                bail!(
                    "Source config file not found: {}",
                    domain.source.config.display()
                );
            }
            Ok(())
        }
    }
}

/// Validates typography configuration.
fn validate_typography(domain: &DomainConfig) -> Result<()> {
    if domain.source.source_type != SourceType::Yaml {
        bail!("Only YAML source type is currently supported for typography");
    }

    let mut source = YamlSource::new(domain.source.config.clone());

    if let Some(ref scales_path) = domain.source.scales {
        source = source.with_scales(scales_path.clone());
    }

    if let Some(ref bp_path) = domain.source.breakpoints {
        source = source.with_breakpoints(bp_path.clone());
    }

    source.validate()
}

//! Cleanup driving adapter.

use crate::config::Config;
use anyhow::Result;
use composition_tokens::CleanEvent;
use composition_tokens::TokenEngine;

pub struct CleanOptions {
    pub domain: Option<String>,
    pub quiet: bool,
}

pub fn execute(engine: &TokenEngine, config: &Config, options: CleanOptions) -> Result<()> {
    engine.clean(
        &config.domains,
        options.domain.as_deref(),
        &mut |event: CleanEvent<'_>| {
            if options.quiet {
                return;
            }
            match event {
                CleanEvent::Started(count) => {
                    let noun = if count == 1 { "domain" } else { "domains" };
                    println!("Cleaning {count} {noun}");
                }
                CleanEvent::Cleaned {
                    domain,
                    directory: Some(path),
                } => println!("  ✓ {domain} ({})", path.display()),
                CleanEvent::Cleaned {
                    domain,
                    directory: None,
                } => println!("  ✓ {domain}"),
                CleanEvent::Skipped(domain) => println!("  · {domain} — nothing to clean"),
            }
        },
    )?;
    if !options.quiet {
        println!("✓ Clean complete");
    }
    Ok(())
}

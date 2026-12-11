//! Cleanup driving adapter.

use crate::config::Config;
use crate::container::Container;
use anyhow::Result;
use application_tokens::ports::inbound::clean::{clean_project, CleanEvent};

pub struct CleanOptions {
    pub domain: Option<String>,
    pub quiet: bool,
}

pub fn execute(container: &Container, config: &Config, options: CleanOptions) -> Result<()> {
    let domains = config
        .domains
        .iter()
        .map(|(name, domain)| (name.clone(), domain.output.clone()))
        .collect();
    clean_project(
        &domains,
        options.domain.as_deref(),
        container,
        container.artifact_remover().as_ref(),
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

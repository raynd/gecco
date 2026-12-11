//! Validation driving adapter; selected sources never use materializing build loaders.

use crate::config::Config;
use anyhow::Result;
use composition_tokens::BuildReporter;
use composition_tokens::TokenEngine;
use composition_tokens::ValidationEvent;

pub struct ValidateOptions {
    pub domain: Option<String>,
    pub quiet: bool,
}

pub fn execute(engine: &TokenEngine, config: &Config, options: ValidateOptions) -> Result<()> {
    let mut build_reporter = super::build::ConsoleBuildReporter {
        quiet: options.quiet,
        dry_run: false,
    };
    engine.validate(
        &config.domains,
        options.domain.as_deref(),
        &mut |event: ValidationEvent<'_>| match event {
            ValidationEvent::Build(event) => build_reporter.report(event),
            ValidationEvent::Validated {
                domain,
                source_description,
            } if !options.quiet => {
                if let Some(source) = source_description {
                    println!("✓ Connected to {source} for domain '{domain}'");
                }
                println!("✓ {domain} is valid");
            }
            ValidationEvent::Failed { domain, error } => {
                eprintln!("✗ {domain} validation failed: {error:#}")
            }
            ValidationEvent::Validated { .. } => {}
        },
    )
}

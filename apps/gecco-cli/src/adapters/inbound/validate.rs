//! Validation driving adapter; selected sources never use materializing build loaders.

use crate::config::Config;
use crate::container::Container;
use anyhow::Result;
use application_tokens::ports::inbound::report::BuildReporter;
use application_tokens::ports::inbound::validate::{validate_project, ValidationEvent};

pub struct ValidateOptions {
    pub domain: Option<String>,
    pub quiet: bool,
}

pub fn execute(container: &Container, config: &Config, options: ValidateOptions) -> Result<()> {
    let project = container.validation_project(config);
    let mut build_reporter = super::build::ConsoleBuildReporter {
        quiet: options.quiet,
        dry_run: false,
    };
    validate_project(
        &project,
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

//! Build driving adapter: translate CLI input and present application events.

use anyhow::Result;
use application_tokens::ports::inbound::build;
use application_tokens::ports::inbound::report::{BuildEvent, BuildReporter};

use crate::config::Config;
use crate::container::Container;

pub struct BuildOptions {
    pub domain: Option<String>,
    pub format: Option<String>,
    pub dry_run: bool,
    pub quiet: bool,
}

pub fn execute(container: &Container, config: &Config, options: BuildOptions) -> Result<()> {
    let project = container.build_project(config);
    let sink = container.get_sink();
    let started_at = std::time::Instant::now();
    let mut reporter = ConsoleBuildReporter {
        quiet: options.quiet,
        dry_run: options.dry_run,
    };
    let written = build::build_project(
        &project,
        &build::BuildOptions {
            domain: options.domain,
            format: options.format,
            dry_run: options.dry_run,
        },
        container,
        sink.as_ref(),
        &mut reporter,
    )?;
    if !options.quiet && !options.dry_run {
        let noun = if written == 1 { "file" } else { "files" };
        println!(
            "\n✓ Build complete — {} {noun} in {:.2}s",
            written,
            started_at.elapsed().as_secs_f32()
        );
    }
    Ok(())
}

pub(crate) struct ConsoleBuildReporter {
    pub quiet: bool,
    pub dry_run: bool,
}

impl BuildReporter for ConsoleBuildReporter {
    fn report(&mut self, event: BuildEvent<'_>) {
        match event {
            BuildEvent::Started(count) if !self.quiet && !self.dry_run => {
                let noun = if count == 1 { "domain" } else { "domains" };
                println!("Building {count} {noun}");
            }
            BuildEvent::DomainStarted(name) if !self.quiet && !self.dry_run => {
                println!("\n▸ {name}");
            }
            BuildEvent::SourceLoaded {
                description,
                contract,
            } if !self.quiet => {
                if contract {
                    println!("✓ Connected to {description} for viewport contract");
                } else {
                    println!("  ✓ connected to {description}");
                }
            }
            BuildEvent::ProjectWarning(message) => eprintln!("⚠ {message}"),
            BuildEvent::DomainWarning(message) if !self.quiet => eprintln!("  ⚠ {message}"),
            BuildEvent::Preview {
                format,
                content,
                multiple_formats,
            } => {
                if multiple_formats {
                    println!("// === {} ===\n", format.to_uppercase());
                }
                println!("{content}");
            }
            BuildEvent::Written(path) if !self.quiet => println!("  ✓ {}", path.display()),
            _ => {}
        }
    }
}

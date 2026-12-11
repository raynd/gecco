//! Standalone demo-generation driving adapter.

use crate::container::Container;
use anyhow::Result;
use application_tokens::ports::inbound::{generate, output::ArtifactOutput};

pub struct GenerateOptions {
    pub domain: String,
    pub format: Option<String>,
    pub stdout: bool,
    pub quiet: bool,
}

pub fn execute(container: &Container, options: GenerateOptions) -> Result<()> {
    let output = generate::generate_tokens(
        &generate::GenerateOptions {
            domain: options.domain,
            format: options.format,
            stdout: options.stdout,
        },
        container.demo_source().as_ref(),
        container.nested_serializer().as_ref(),
        container.get_sink().as_ref(),
    )?;
    match output {
        ArtifactOutput::Preview(content) => println!("{content}"),
        ArtifactOutput::Written(path) if !options.quiet => {
            println!("✓ Generated {}", path.display())
        }
        ArtifactOutput::Written(_) => {}
    }
    Ok(())
}

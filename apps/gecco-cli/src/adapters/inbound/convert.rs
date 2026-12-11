//! Conversion driving adapter.

use crate::container::Container;
use anyhow::Result;
use application_tokens::ports::inbound::{convert, output::ArtifactOutput};

pub struct ConvertOptions {
    pub input: String,
    pub output: Option<String>,
    pub format: Option<String>,
    pub stdout: bool,
    pub quiet: bool,
}

pub fn execute(container: &Container, options: ConvertOptions) -> Result<()> {
    let request = convert::ConvertOptions {
        input: options.input.into(),
        output: options.output.map(Into::into),
        format: options.format,
        stdout: options.stdout,
    };
    let output = convert::convert_tokens(
        &request,
        container.conversion_source(&request.input).as_ref(),
        container.registry_serializer().as_ref(),
        container.get_sink().as_ref(),
    )?;
    match output {
        ArtifactOutput::Preview(content) => println!("{content}"),
        ArtifactOutput::Written(path) if !options.quiet => {
            println!("✓ Converted to {}", path.display())
        }
        ArtifactOutput::Written(_) => {}
    }
    Ok(())
}

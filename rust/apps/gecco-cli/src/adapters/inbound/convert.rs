//! Conversion driving adapter.

use anyhow::Result;
use composition_tokens::ArtifactOutput;
use composition_tokens::TokenEngine;

pub struct ConvertOptions {
    pub input: String,
    pub output: Option<String>,
    pub format: Option<String>,
    pub stdout: bool,
    pub quiet: bool,
}

pub fn execute(engine: &TokenEngine, options: ConvertOptions) -> Result<()> {
    let request = composition_tokens::ConvertOptions {
        input: options.input.into(),
        output: options.output.map(Into::into),
        format: options.format,
        stdout: options.stdout,
    };
    let output = engine.convert(&request)?;
    match output {
        ArtifactOutput::Preview(content) => println!("{content}"),
        ArtifactOutput::Written(path) if !options.quiet => {
            println!("✓ Converted to {}", path.display())
        }
        ArtifactOutput::Written(_) => {}
    }
    Ok(())
}

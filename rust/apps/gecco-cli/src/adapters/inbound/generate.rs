//! Standalone demo-generation driving adapter.

use anyhow::Result;
use composition_tokens::ArtifactOutput;
use composition_tokens::TokenEngine;

pub struct GenerateOptions {
    pub domain: String,
    pub format: Option<String>,
    pub stdout: bool,
    pub quiet: bool,
}

pub fn execute(engine: &TokenEngine, options: GenerateOptions) -> Result<()> {
    let output = engine.generate(&composition_tokens::GenerateOptions {
        domain: options.domain,
        format: options.format,
        stdout: options.stdout,
    })?;
    match output {
        ArtifactOutput::Preview(content) => println!("{content}"),
        ArtifactOutput::Written(path) if !options.quiet => {
            println!("✓ Generated {}", path.display())
        }
        ArtifactOutput::Written(_) => {}
    }
    Ok(())
}

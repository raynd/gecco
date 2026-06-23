//! Convert command — transforms tokens between formats.
//!
//! # Usage
//!
//! ```sh
//! artx convert colors.yaml                  # Convert to JSON
//! artx convert colors.yaml colors.json      # Convert to specific format
//! artx convert colors.json --to yaml        # Explicit output format
//! artx convert colors.yaml --stdout         # Print to console
//! ```

use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

use artx_parser::parse_file;
use artx_core::domain::resolver::resolve_batch;
#[allow(deprecated)]
use artx_core::domain::dtcg::to_legacy_batch;

/// Convert command options.
pub struct ConvertOptions {
    /// Input file path
    pub input: String,

    /// Output file path (optional, derives from input if not provided)
    pub output: Option<String>,

    /// Output format (optional, derives from output path if not provided)
    pub format: Option<String>,

    /// Print to stdout instead of writing file
    pub stdout: bool,

    /// Suppress success messages
    pub quiet: bool,
}

/// Executes the convert command.
///
/// Flow:
/// 1. Parse input file (format auto-detected from extension)
/// 2. Resolve all references and aliases
/// 3. Convert to output format
/// 4. Write to file or stdout
pub fn execute(options: ConvertOptions) -> Result<()> {
    let input_path = Path::new(&options.input);

    // Parse input file
    let resolved_batch = parse_file(input_path)
        .context("Failed to parse input file")?;

    // Resolve all references
    let resolved_batch = resolve_batch(resolved_batch)
        .context("Failed to resolve references")?;

    // Determine output format
    let output_format = if let Some(ref fmt) = options.format {
        fmt.clone()
    } else if let Some(ref out) = options.output {
        infer_format(out)?
    } else {
        // Default to JSON
        "json".to_string()
    };

    // Serialize to output format
    let output_str = match output_format.as_str() {
        "json" => serialize_json(&resolved_batch)?,
        "yaml" => serialize_yaml(&resolved_batch)?,
        _ => anyhow::bail!("Unsupported output format: {}", output_format),
    };

    // Output result
    if options.stdout {
        println!("{}", output_str);
    } else {
        let output_path = if let Some(ref out) = options.output {
            out.clone()
        } else {
            // Derive from input, changing extension
            let mut out_path = input_path.to_path_buf();
            out_path.set_extension(output_format.as_str());
            out_path.to_string_lossy().to_string()
        };

        fs::write(&output_path, output_str)
            .context("Failed to write output file")?;

        if !options.quiet {
            println!("✓ Converted to {}", output_path);
        }
    }

    Ok(())
}

/// Infer output format from file extension.
fn infer_format(path: &str) -> Result<String> {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .ok_or_else(|| anyhow::anyhow!("Cannot infer format from path: {}", path))?;

    match ext.to_lowercase().as_str() {
        "json" => Ok("json".to_string()),
        "yaml" | "yml" => Ok("yaml".to_string()),
        _ => anyhow::bail!("Unsupported file extension: {}", ext),
    }
}

/// Serialize ResolvedTokenBatch to JSON.
fn serialize_json(batch: &artx_core::domain::dtcg::ResolvedTokenBatch) -> Result<String> {
    // Phase 2: Handler pipeline completion
    // This currently uses legacy bridge for compatibility
    // Future (v0.7.0): Will serialize ResolvedTokenBatch directly as DTCG JSON
    // 
    // Current approach: ResolvedTokenBatch → legacy TokenBatch → JSON
    // Better approach: ResolvedTokenBatch → JSON directly
    // 
    // Blocked by: ResolvedTokenBatch needs #[derive(Serialize)]
    //             Need to update artx-core/Cargo.toml with serde feature
    #[allow(deprecated)]
    let legacy = to_legacy_batch(batch);
    serde_json::to_string_pretty(&legacy)
        .context("Failed to serialize to JSON")
}

/// Serialize ResolvedTokenBatch to YAML.
fn serialize_yaml(batch: &artx_core::domain::dtcg::ResolvedTokenBatch) -> Result<String> {
    // Phase 2: Handler pipeline completion
    // This currently uses legacy bridge for compatibility
    // Future (v0.7.0): Will serialize ResolvedTokenBatch directly as DTCG YAML
    // 
    // Current approach: ResolvedTokenBatch → legacy TokenBatch → YAML
    // Better approach: ResolvedTokenBatch → YAML directly
    // 
    // Blocked by: ResolvedTokenBatch needs #[derive(Serialize)]
    //             Need to update artx-core/Cargo.toml with serde feature
    #[allow(deprecated)]
    let legacy = to_legacy_batch(batch);
    serde_yaml::to_string(&legacy)
        .context("Failed to serialize to YAML")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_infer_format_json() {
        assert_eq!(infer_format("colors.json").unwrap(), "json");
    }

    #[test]
    fn test_infer_format_yaml() {
        assert_eq!(infer_format("colors.yaml").unwrap(), "yaml");
        assert_eq!(infer_format("colors.yml").unwrap(), "yaml");
    }

    #[test]
    fn test_infer_format_invalid() {
        assert!(infer_format("colors.txt").is_err());
        assert!(infer_format("colors").is_err());
    }
}

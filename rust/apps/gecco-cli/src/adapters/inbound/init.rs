//! Init command — initializes a new gecco project.
//!
//! # Usage
//!
//! ```sh
//! gecco init                      # Initialize in current directory
//! gecco init --template minimal   # Use minimal template
//! gecco init my-project           # Initialize in new directory
//! ```

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

const DEFAULT_TEMPLATE_CONFIG: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../nodejs/packages/gecco-create/templates/default/gecco.config.yaml.hbs"
));
const DEFAULT_TEMPLATE_TYPOGRAPHY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../nodejs/packages/gecco-create/templates/default/tokens/typography.tokens.yaml"
));
const DEFAULT_TEMPLATE_SCALES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../nodejs/packages/gecco-create/templates/default/tokens/scales.yaml"
));
const DEFAULT_TEMPLATE_VIEWPORTS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../nodejs/packages/gecco-create/templates/default/tokens/viewports.yaml"
));
const MINIMAL_TEMPLATE_CONFIG: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../nodejs/packages/gecco-create/templates/minimal/gecco.config.yaml.hbs"
));
const MINIMAL_TEMPLATE_TYPOGRAPHY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../nodejs/packages/gecco-create/templates/minimal/tokens/typography.tokens.yaml"
));

/// Init command options.
pub struct InitOptions {
    /// Target directory (defaults to current directory)
    pub directory: Option<PathBuf>,

    /// Template to use: "default" or "minimal"
    pub template: String,

    /// Token prefix
    pub prefix: String,

    /// Suppress output
    pub quiet: bool,

    /// Overwrite existing files
    pub force: bool,
}

/// Executes the init command.
pub fn execute(options: InitOptions) -> Result<()> {
    let target_dir = options
        .directory
        .clone()
        .unwrap_or_else(|| PathBuf::from("."));

    // Create target directory if it doesn't exist
    if !target_dir.exists() {
        fs::create_dir_all(&target_dir)
            .with_context(|| format!("Failed to create directory: {}", target_dir.display()))?;
    }

    // Check if config already exists
    let config_path = target_dir.join("gecco.config.yaml");
    if config_path.exists() && !options.force {
        bail!("gecco.config.yaml already exists. Use --force to overwrite.");
    }

    // Generate files based on template
    match options.template.as_str() {
        "default" => generate_default_template(&target_dir, &options)?,
        "minimal" => generate_minimal_template(&target_dir, &options)?,
        _ => bail!(
            "Unknown template '{}'. Available: default, minimal",
            options.template
        ),
    }

    if !options.quiet {
        println!("✓ Initialized gecco project in {}", target_dir.display());
        println!();
        println!("Next steps:");
        println!("  1. Edit tokens in ./tokens/");
        println!("  2. Run: gecco build");
        println!("  3. Find output in ./build/");
    }

    Ok(())
}

/// Generates the default template with full typography setup.
fn generate_default_template(target_dir: &Path, options: &InitOptions) -> Result<()> {
    // Create directories
    let tokens_dir = target_dir.join("tokens");
    fs::create_dir_all(&tokens_dir)?;

    let config = DEFAULT_TEMPLATE_CONFIG.replace("{{tokenPrefix}}", &options.prefix);
    write_file(target_dir.join("gecco.config.yaml"), &config)?;
    write_file(
        tokens_dir.join("typography.tokens.yaml"),
        DEFAULT_TEMPLATE_TYPOGRAPHY,
    )?;
    write_file(tokens_dir.join("scales.yaml"), DEFAULT_TEMPLATE_SCALES)?;
    write_file(
        tokens_dir.join("viewports.yaml"),
        DEFAULT_TEMPLATE_VIEWPORTS,
    )?;

    // .gitignore
    let gitignore = r#"# Build output
/build/

# Dependencies
/node_modules/

# Editor
.vscode/
.idea/
*.swp
*.swo

# OS
.DS_Store
Thumbs.db
"#;
    write_file(target_dir.join(".gitignore"), gitignore)?;

    Ok(())
}

/// Generates the minimal template with inline configuration.
fn generate_minimal_template(target_dir: &Path, options: &InitOptions) -> Result<()> {
    // Create directories
    let tokens_dir = target_dir.join("tokens");
    fs::create_dir_all(&tokens_dir)?;

    let config = MINIMAL_TEMPLATE_CONFIG.replace("{{tokenPrefix}}", &options.prefix);
    write_file(target_dir.join("gecco.config.yaml"), &config)?;
    write_file(
        tokens_dir.join("typography.tokens.yaml"),
        MINIMAL_TEMPLATE_TYPOGRAPHY,
    )?;

    // .gitignore
    let gitignore = "# Build output\n/build/\n";
    write_file(target_dir.join(".gitignore"), gitignore)?;

    Ok(())
}

/// Helper to write a file.
fn write_file(path: PathBuf, content: &str) -> Result<()> {
    fs::write(&path, content).with_context(|| format!("Failed to write: {}", path.display()))
}

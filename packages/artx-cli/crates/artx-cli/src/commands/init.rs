//! Init command — initializes a new artx project.
//!
//! # Usage
//!
//! ```sh
//! artx init                      # Initialize in current directory
//! artx init --template minimal   # Use minimal template
//! artx init my-project           # Initialize in new directory
//! ```

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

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
    let config_path = target_dir.join("artx.config.yaml");
    if config_path.exists() && !options.force {
        bail!("artx.config.yaml already exists. Use --force to overwrite.");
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
        println!("✓ Initialized artx project in {}", target_dir.display());
        println!();
        println!("Next steps:");
        println!("  1. Edit tokens in ./tokens/");
        println!("  2. Run: artx build");
        println!("  3. Find output in ./build/");
    }

    Ok(())
}

/// Generates the default template with full typography setup.
fn generate_default_template(target_dir: &Path, options: &InitOptions) -> Result<()> {
    // Create directories
    let tokens_dir = target_dir.join("tokens");
    fs::create_dir_all(&tokens_dir)?;

    // artx.config.yaml
    let config = format!(
        r#"# Artx Configuration
# See: https://github.com/raynd/artx

settings:
  prefix: "{prefix}"

domains:
  typography:
    source:
      type: yaml
      config: ./tokens/typography.yaml
      scales: ./tokens/scales.yaml
      breakpoints: ./tokens/breakpoints.yaml
    output:
      directory: ./build/typography
      filename: tokens
      formats: [css, scss, js, json]
    naming:
      static: "{{prefix}}-type-{{name}}-{{property}}-{{viewport}}"
      working: "{{prefix}}-type-{{name}}-{{property}}"
    subject: type
"#,
        prefix = options.prefix
    );
    write_file(target_dir.join("artx.config.yaml"), &config)?;

    // tokens/typography.yaml - DTCG compliant
    let typography = r#"# Typography Tokens
# DTCG-compliant: https://www.designtokens.org/tr/2025.10/format/

$type: typography
$description: "Typography design tokens"

font:
  family:
    sans:
      $type: fontFamily
      $value: ["system-ui", "-apple-system", "sans-serif"]
      $description: "Primary sans-serif font stack"

typography:
  $type: typography
  $extensions:
    ds:
      scale: major-third
      base:
        fontSize: 1rem

  small:
    $type: typography
    $description: "Small text, captions, labels"
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 400
    $extensions:
      ds:
        group: body
        step: -1
        responsive:
          sm: 1
          lg: 1
          xl: 1
        lineHeight:
          sm: 1.4

  body:
    $type: typography
    $description: "Standard body text (baseline)"
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 400
    $extensions:
      ds:
        group: body
        step: 0
        responsive:
          sm: 1
          lg: 1.05
          xl: 1.1
        lineHeight:
          sm: 1.5

  large:
    $type: typography
    $description: "Large body text, lead paragraphs"
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 400
    $extensions:
      ds:
        group: body
        step: 1
        responsive:
          sm: 1
          lg: 1.1
          xl: 1.15
        lineHeight:
          sm: 1.4

  heading:
    $type: typography
    $description: "Section headings"
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 700
    $extensions:
      ds:
        group: heading
        step: 2
        responsive:
          sm: 1
          lg: 1.2
          xl: 1.3
        lineHeight:
          sm: 1.2

  display:
    $type: typography
    $description: "Display headings, hero text"
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 700
    $extensions:
      ds:
        group: display
        step: 3
        responsive:
          sm: 1
          lg: 1.4
          xl: 1.6
        lineHeight:
          sm: 1.1
"#;
    write_file(tokens_dir.join("typography.yaml"), typography)?;

    // tokens/scales.yaml - DTCG compliant
    let scales = r#"# Scale Tokens
# DTCG-compliant: https://www.designtokens.org/tr/2025.10/format/

$type: number
$description: "Modular scale presets"

scale:
  minor-third:
    $type: number
    $value: 1.2
    $description: "Balanced, versatile"

  major-third:
    $type: number
    $value: 1.25
    $description: "Classic typographic ratio"

  perfect-fourth:
    $type: number
    $value: 1.333
    $description: "Strong contrast, editorial"

  golden-ratio:
    $type: number
    $value: 1.618
    $description: "Classical proportions"
"#;
    write_file(tokens_dir.join("scales.yaml"), scales)?;

    // tokens/breakpoints.yaml - DTCG compliant with object values
    let breakpoints = r#"# Breakpoint Tokens
# DTCG-compliant: https://www.designtokens.org/tr/2025.10/format/

$type: dimension
$description: "Responsive breakpoints"

breakpoint:
  sm:
    $type: dimension
    $value:
      value: 640
      unit: px
    $description: "Mobile landscape"

  md:
    $type: dimension
    $value:
      value: 768
      unit: px
    $description: "Tablet portrait"

  lg:
    $type: dimension
    $value:
      value: 1024
      unit: px
    $description: "Laptop"

  xl:
    $type: dimension
    $value:
      value: 1280
      unit: px
    $description: "Desktop"

  2xl:
    $type: dimension
    $value:
      value: 1536
      unit: px
    $description: "Large desktop"
"#;
    write_file(tokens_dir.join("breakpoints.yaml"), breakpoints)?;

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

    // artx.config.yaml (minimal)
    let config = format!(
        r#"# Artx Configuration (Minimal)
# See: https://github.com/raynd/artx

settings:
  prefix: "{prefix}"

domains:
  typography:
    source:
      type: yaml
      config: ./tokens/typography.yaml
    output:
      directory: ./build
      filename: tokens
      formats: [css]
    subject: type
"#,
        prefix = options.prefix
    );
    write_file(target_dir.join("artx.config.yaml"), &config)?;

    // tokens/typography.yaml (minimal, DTCG compliant)
    let typography = r#"# Typography Tokens (Minimal)
# DTCG-compliant: https://www.designtokens.org/tr/2025.10/format/

$type: typography

font:
  family:
    sans:
      $type: fontFamily
      $value: ["system-ui", "-apple-system", "sans-serif"]

typography:
  $type: typography
  $extensions:
    ds:
      scale: major-third
      base:
        fontSize: 1rem

  body:
    $type: typography
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 400
    $extensions:
      ds:
        group: body
        step: 0
        responsive:
          default: 1
        lineHeight:
          default: 1.5

  heading:
    $type: typography
    $value:
      fontFamily: "{font.family.sans}"
      fontWeight: 700
    $extensions:
      ds:
        group: heading
        step: 2
        responsive:
          default: 1
        lineHeight:
          default: 1.2
"#;
    write_file(tokens_dir.join("typography.yaml"), typography)?;

    // .gitignore
    let gitignore = "# Build output\n/build/\n";
    write_file(target_dir.join(".gitignore"), gitignore)?;

    Ok(())
}

/// Helper to write a file.
fn write_file(path: PathBuf, content: &str) -> Result<()> {
    fs::write(&path, content).with_context(|| format!("Failed to write: {}", path.display()))
}

---
title: Extending Nova
description: How to extend Nova with custom adapters and domains.
---

Nova's hexagonal architecture makes it easy to add new sources and outputs without modifying core logic.

## Adding a Source Adapter

Source adapters implement the `TokenSource` trait to load tokens from external systems.

### Example: Figma Adapter

```rust
// crates/adapter-figma/src/lib.rs

use generator_core::ports::TokenSource;
use generator_core::domain::models::TypographyInput;
use anyhow::Result;

pub struct FigmaSource {
    api_key: String,
    file_id: String,
}

impl FigmaSource {
    pub fn new(api_key: String, file_id: String) -> Self {
        Self { api_key, file_id }
    }
}

impl TokenSource for FigmaSource {
    fn load_typography(&self) -> Result<TypographyInput> {
        // 1. Fetch from Figma Variables API
        // 2. Parse response
        // 3. Map to domain models
        todo!()
    }
    
    fn validate(&self) -> Result<()> {
        // Validate API access
        todo!()
    }
}
```

### Wire in CLI

```rust
// crates/cli/src/commands/typo.rs

match config.source {
    "yaml" => Box::new(YamlSource::new(&config.path)),
    "figma" => Box::new(FigmaSource::new(api_key, file_id)),
    _ => anyhow::bail!("Unknown source"),
}
```

## Adding a Renderer Adapter

Renderer adapters implement the `TokenRenderer` trait to output tokens in different formats.

### Example: Tailwind Adapter

```rust
// crates/adapter-tailwind/src/lib.rs

use generator_core::ports::TokenRenderer;
use generator_core::domain::models::ComputedToken;
use generator_core::domain::naming::TokenNaming;
use anyhow::Result;

pub struct TailwindRenderer;

impl TokenRenderer for TailwindRenderer {
    fn render(
        &self,
        tokens: &[ComputedToken],
        naming: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        let mut output = String::from("module.exports = {\n  theme: {\n    extend: {\n");
        
        output.push_str("      fontSize: {\n");
        for token in tokens {
            output.push_str(&format!(
                "        '{}': '{}',\n",
                token.name, token.font_size
            ));
        }
        output.push_str("      },\n");
        
        output.push_str("    },\n  },\n};\n");
        Ok(output)
    }
    
    fn extension(&self) -> &str {
        "js"
    }
    
    fn output_subdir(&self) -> &str {
        "tailwind"
    }
}
```

### Add to CLI

```rust
// crates/cli/src/commands/typo.rs

fn select_renderer(format: &str) -> Box<dyn TokenRenderer> {
    match format {
        "css" => Box::new(CssRenderer),
        "scss" => Box::new(ScssRenderer),
        "js" => Box::new(JsRenderer),
        "json" => Box::new(JsonRenderer),
        "tailwind" => Box::new(TailwindRenderer),
        _ => panic!("Unknown format"),
    }
}
```

## Adding a Domain

To add a new token domain (colors, spacing):

### 1. Add Domain Models

```rust
// crates/generator-core/src/domain/colors/mod.rs

pub mod models;
pub mod compute;

// crates/generator-core/src/domain/colors/models.rs

pub struct ColorInput {
    pub primitives: Vec<ColorPrimitive>,
    pub semantic: Vec<SemanticColor>,
}

pub struct ColorPrimitive {
    pub name: String,
    pub value: String,  // "#3b82f6"
}

pub struct SemanticColor {
    pub name: String,
    pub reference: String,  // "blue.500"
}

pub struct ComputedColor {
    pub name: String,
    pub value: String,
    pub contrast_ratio: Option<f64>,
}
```

### 2. Add Computation Logic

```rust
// crates/generator-core/src/domain/colors/compute.rs

use super::models::*;

pub fn compute_all(input: &ColorInput) -> Vec<ComputedColor> {
    let mut tokens = Vec::new();
    
    for primitive in &input.primitives {
        tokens.push(ComputedColor {
            name: primitive.name.clone(),
            value: primitive.value.clone(),
            contrast_ratio: None,
        });
    }
    
    // Resolve semantic references
    for semantic in &input.semantic {
        let resolved = resolve_reference(&semantic.reference, &input.primitives);
        tokens.push(ComputedColor {
            name: semantic.name.clone(),
            value: resolved,
            contrast_ratio: None,
        });
    }
    
    tokens
}
```

### 3. Extend Ports (Optional)

You can either extend `TokenSource` or create a new trait:

```rust
// Option A: Extend TokenSource
pub trait TokenSource {
    fn load_typography(&self) -> Result<TypographyInput>;
    fn load_colors(&self) -> Result<ColorInput>;  // New
    fn validate(&self) -> Result<()>;
}

// Option B: Separate trait (preferred)
pub trait ColorSource {
    fn load(&self) -> Result<ColorInput>;
    fn validate(&self) -> Result<()>;
}
```

### 4. Add CLI Command

```rust
// crates/cli/src/commands/colors.rs

use clap::Subcommand;

#[derive(Subcommand)]
pub enum ColorsCommand {
    Validate,
    Build {
        #[arg(long, default_value = "css")]
        format: String,
    },
    Clean,
}

pub fn handle(command: ColorsCommand, config: &Config) -> Result<()> {
    match command {
        ColorsCommand::Validate => validate(config),
        ColorsCommand::Build { format } => build(config, &format),
        ColorsCommand::Clean => clean(config),
    }
}
```

## Testing Adapters

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_render_output() {
        let tokens = vec![
            ComputedToken {
                name: "body-copy".to_string(),
                viewport: "vps".to_string(),
                font_size: "1.5rem".to_string(),
                line_height: 1.5,
                group: "body".to_string(),
            },
        ];
        
        let naming = TokenNaming::new("ds", "type", ...);
        let renderer = TailwindRenderer;
        
        let output = renderer.render(&tokens, &naming, &context).unwrap();
        
        assert!(output.contains("fontSize"));
        assert!(output.contains("'body-copy'"));
    }
}
```

## Dependency Rules

Remember the hexagonal rules:

1. **Domain depends on nothing** — no I/O, no serde
2. **Adapters depend on domain** — import ports and models
3. **CLI depends on everything** — it's the composition root

```
cli ──▶ generator-core ◀── adapter-yaml
         ▲
         │
    adapter-css
    adapter-scss
    adapter-tailwind (new)
```

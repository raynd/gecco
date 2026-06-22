# Pipeline Migration Plan — Steps 12–17

> **Status:** ✅ ALL COMPLETE (Steps 12-17 + Phase 11)
> **Completion Date:** 2026-06-22
> **Result:** DTCG-first architecture live, all legacy code removed
> **Verification:** 29 tests passing, 0 warnings, regression-tested (output identical)
> **Commits:** cd74fc8 (step 17) through 73507fc (step 13), 5 total
> **Last updated:** 2026-06-22

---

## Pre-Requisites: Capture Regression Baseline

Before starting ANY implementation, capture the current output:

```sh
cd packages/artx-website
cargo run --quiet --manifest-path ../artx-cli/Cargo.toml -- build --dry-run > /tmp/artx-regression-baseline.txt 2>/dev/null
```

After each step: re-run and `diff` against baseline. Must be identical.

---

## Step 12: Update `config.rs` — Add `generate` Section

**File:** `packages/artx-cli/crates/artx-cli/src/config.rs`

### 12.1 — Add `GenerateConfig` to public structs

Add after `NamingConfig` (around line 157):

```rust
/// Configuration for token generation (optional — only for scale-based domains).
#[derive(Debug, Clone)]
pub struct GenerateConfig {
    /// Generation strategy (currently only "scale")
    pub strategy: String,
    /// Scale preset name (e.g., "major-third") or numeric ratio
    pub scale: String,
    /// Base font size value
    pub base_value: f64,
    /// Base font size unit
    pub base_unit: String,
    /// Named steps to generate: name → step number
    pub steps: HashMap<String, i32>,
    /// Font family (optional)
    pub font_family: Option<Vec<String>>,
    /// Viewport names (ordered)
    pub viewports: Option<Vec<String>>,
    /// Responsive multipliers per viewport
    pub responsive: Option<HashMap<String, f64>>,
    /// Breakpoint values per viewport (e.g., "md" → "768px")
    pub breakpoints: Option<HashMap<String, String>>,
}
```

### 12.2 — Add `generate` field to `DomainConfig`

```rust
pub struct DomainConfig {
    pub generate: Option<GenerateConfig>,  // ADD THIS
    pub source: SourceConfig,
    pub output: OutputConfig,
    pub naming: NamingConfig,
    pub subject: String,
}
```

### 12.3 — Add raw deserialization structs

Add to the raw config section:

```rust
#[derive(Debug, Deserialize)]
struct RawDomain {
    generate: Option<RawGenerate>,  // ADD THIS
    source: RawSource,
    output: RawOutput,
    naming: Option<RawNaming>,
    subject: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawGenerate {
    strategy: String,
    scale: String,
    base: RawBase,
    steps: HashMap<String, i32>,
    font_family: Option<Vec<String>>,
    viewports: Option<Vec<String>>,
    responsive: Option<HashMap<String, f64>>,
    breakpoints: Option<HashMap<String, String>>,
}

#[derive(Debug, Deserialize)]
struct RawBase {
    value: f64,
    unit: String,
}
```

### 12.4 — Update `resolve_domain()` to handle generate

In the `resolve_domain()` function, add:

```rust
fn resolve_domain(name: &str, raw: RawDomain, base_dir: &Path, _settings: &Settings) -> DomainConfig {
    // ... existing code ...

    let generate = raw.generate.map(|g| GenerateConfig {
        strategy: g.strategy,
        scale: g.scale,
        base_value: g.base.value,
        base_unit: g.base.unit,
        steps: g.steps,
        font_family: g.font_family,
        viewports: g.viewports,
        responsive: g.responsive,
        breakpoints: g.breakpoints,
    });

    DomainConfig {
        generate,  // ADD THIS
        source: SourceConfig { ... },
        output: OutputConfig { ... },
        naming: NamingConfig { ... },
        subject: ...,
    }
}
```

### 12.5 — Remove legacy `typo:` support

Delete:
- `RawLegacyTypo` struct (lines 89-101)
- `typo: Option<RawLegacyTypo>` from `RawConfig` (line 49)
- `resolve_legacy_typo()` function (lines 276-308)
- The legacy block in `resolve()` (lines 230-233)

### 12.6 — Test gate

```sh
cargo test --all    # Must pass (config loading for existing configs unchanged)
cargo run -- build --dry-run  # From artx-website — output unchanged
```

---

## Step 13: Rewrite `build.rs` — New Pipeline

**File:** `packages/artx-cli/crates/artx-cli/src/commands/build.rs`

This is the critical step. The new `build_domain()` function must:
1. Optionally run generation (if `generate` config exists)
2. Parse the token file using `artx-parser`
3. Resolve aliases using `artx-core::domain::resolver`
4. Convert to `TokenBatch` (the type renderers already accept)
5. Render using existing renderers (unchanged)

### 13.1 — Keep old pipeline as temporary fallback

Initially, keep the old path working for `source.type: yaml` while building the new path for `source.type: file`. This way existing configs DON'T break:

```rust
fn build_domain(
    name: &str,
    domain: &DomainConfig,
    config: &Config,
    options: &BuildOptions,
) -> Result<()> {
    // NEW PATH: if source type is "file" (or future: auto-detected)
    if domain.source.source_type == SourceType::File {
        return build_domain_new(name, domain, config, options);
    }

    // OLD PATH: existing pipeline (unchanged, temporary)
    build_domain_legacy(name, domain, config, options)
}
```

Move the ENTIRE current `build_domain()` body into `build_domain_legacy()`.

### 13.2 — Implement `build_domain_new()`

```rust
use artx_parser::parse_file;
use artx_core::domain::resolver::resolve_batch;
use artx_core::domain::dtcg::to_legacy_batch;
use artx_generate::{ScaleConfig, ScaleGenerator};

fn build_domain_new(
    name: &str,
    domain: &DomainConfig,
    config: &Config,
    options: &BuildOptions,
) -> Result<()> {
    // Step 1: Auto-generate if configured
    if let Some(ref gen_config) = domain.generate {
        run_generation(gen_config, &domain.source.config)?;
    }

    // Step 2: Parse token file (JSON or YAML — auto-detected from extension)
    let parsed = parse_file(&domain.source.config)
        .with_context(|| format!("Failed to parse: {}", domain.source.config.display()))?;

    // Step 3: Resolve aliases and references
    let resolved = resolve_batch(parsed)
        .context("Failed to resolve token references")?;

    // Step 4: Convert DTCG model → TokenBatch (what renderers accept)
    let batch = to_legacy_batch(&resolved);

    if batch.is_empty() {
        return Ok(());
    }

    // Step 5: Extract viewports and breakpoints from resolved tokens
    let mut viewports = Vec::new();
    let mut breakpoints = HashMap::new();

    for token in batch.responsive_tokens() {
        if let TokenScope::Responsive { viewport } = &token.scope {
            if !viewports.contains(viewport) {
                viewports.push(viewport.clone());
            }
        }
    }

    // Get breakpoints from generate config or metadata
    if let Some(ref gen_config) = domain.generate {
        if let Some(ref bp) = gen_config.breakpoints {
            breakpoints = bp.clone();
        }
    }

    // Step 6: Create naming + context
    let naming = TokenNaming::new(
        domain.naming.static_pattern.as_deref(),
        domain.naming.working_pattern.as_deref(),
    );

    let context = RenderContext {
        prefix: config.settings.prefix.clone(),
        subject: domain.subject.clone(),
        viewports,
        breakpoints,
    };

    // Step 7: Render each format
    let formats: Vec<String> = if let Some(ref fmt) = options.format {
        vec![fmt.clone()]
    } else {
        domain.output.formats.clone()
    };

    let num_formats = formats.len();

    for format_str in formats {
        let format = OutputFormat::from_str(&format_str)?;
        let renderer = output::select_renderer(&format);
        let output_str = renderer.render(&batch, &naming, &context)?;

        if options.dry_run {
            if num_formats > 1 {
                println!("// === {} ===\n", format_str.to_uppercase());
            }
            println!("{}", output_str);
        } else {
            let sub_dir = domain.output.directory.join(renderer.output_subdir());
            fs::create_dir_all(&sub_dir)?;
            let out_path = sub_dir.join(format!("{}.{}", domain.output.filename, renderer.extension()));
            fs::write(&out_path, &output_str)?;
            if !options.quiet {
                println!("✓ Generated {}", out_path.display());
            }
        }
    }

    Ok(())
}
```

### 13.3 — Implement `run_generation()`

```rust
fn run_generation(gen_config: &GenerateConfig, output_path: &Path) -> Result<()> {
    let ratio = artx_generate::TypographyGenerator::preset_ratio(&gen_config.scale)
        .unwrap_or_else(|_| gen_config.scale.parse::<f64>().unwrap_or(1.25));

    let config = ScaleConfig {
        ratio,
        base: artx_core::domain::dtcg::DimensionValue {
            value: gen_config.base_value,
            unit: gen_config.base_unit.clone(),
        },
        steps: gen_config.steps.clone(),
        font_family: gen_config.font_family.as_ref().map(|f| {
            artx_core::domain::dtcg::FontFamilyValue::Multiple(f.clone())
        }),
        font_weights: None,
        line_heights: None,
        viewports: gen_config.viewports.clone(),
        responsive: gen_config.responsive.clone(),
        breakpoints: gen_config.breakpoints.clone(),
        step_responsive: None,
    };

    let batch = ScaleGenerator::new(config).generate()
        .context("Scale generation failed")?;

    // Serialize batch to YAML token file
    // (For now, write a simple DTCG-compliant structure)
    let yaml = serialize_generated_batch(&batch, gen_config)?;

    // Ensure parent directory exists
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(output_path, yaml)
        .with_context(|| format!("Failed to write generated tokens: {}", output_path.display()))?;

    Ok(())
}
```

### 13.4 — Update `Cargo.toml` dependency

In `crates/artx-cli/Cargo.toml`, ensure `artx-generate` is listed:

```toml
[dependencies]
artx-generate = { path = "../artx-generate" }
```

(It likely is already from step 10.)

### 13.5 — Add `SourceType::File` to config

In `config.rs`, update the `SourceType` enum and its resolution:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceType {
    Yaml,   // Current (legacy) — uses artx-source-yaml pipeline
    File,   // New — uses artx-parser (auto-detects JSON/YAML)
    Figma,  // Future
}
```

Update `resolve_domain()`:
```rust
let source_type = match raw.source.source_type.as_str() {
    "file" => SourceType::File,
    "figma" => SourceType::Figma,
    _ => SourceType::Yaml,  // Default: legacy behavior
};
```

### 13.6 — Test gate

```sh
cargo test --all
# Test with EXISTING configs (source.type: yaml) — output unchanged
cd packages/artx-website && cargo run --manifest-path ../artx-cli/Cargo.toml -- build --dry-run > /tmp/after.txt
diff /tmp/artx-regression-baseline.txt /tmp/after.txt  # Must be empty
```

---

## Step 14: Migrate Token Files to New Pipeline

Once `build_domain_new()` works with `source.type: file`, migrate ALL token files + configs:

### 14.1 — Create DTCG-compliant token files

For each existing `tokens/typography.yaml`, create equivalent DTCG files that `artx-parser` can read. The key change: instead of relying on `$extensions.ds` with step/scale metadata (which the old pipeline uses to COMPUTE values), write CONCRETE VALUES that the parser can directly read.

**Strategy:** Run the OLD pipeline to generate concrete values, then write them as DTCG tokens.

For the website (`packages/artx-website`), the simplest approach:

1. Run `artx build --dry-run` to see computed values
2. Create a `tokens/typography.tokens.yaml` with those values as explicit DTCG tokens
3. Update `artx.config.yaml` to use `source.type: file` + point to new file

Example generated file:

```yaml
# tokens/typography.tokens.yaml — DTCG-compliant
# Generated from major-third scale, base 1rem

$type: typography

typography:
  overline:
    $type: dimension
    $value:
      value: 0.512
      unit: rem
    $extensions:
      artx:
        group: body
        property: font-size
        responsive:
          sm: 0.512
          md: 0.512
          lg: 0.512
          xl: 0.512
          2xl: 0.512
```

**OR** (simpler for the migration): Use the `generate:` config approach:

```yaml
# artx.config.yaml — updated
domains:
  typography:
    generate:
      strategy: scale
      scale: major-third
      base: { value: 1, unit: rem }
      steps:
        overline: -3
        caption: -2
        code: -1
        body-copy: 0
        # ... all steps
      viewports: [sm, md, lg, xl, 2xl]
      responsive:
        sm: 1.0
        md: 1.0
        lg: 1.0
        xl: 1.0
        2xl: 1.0
      breakpoints:
        md: 768px
        lg: 1024px
        xl: 1280px
        2xl: 1536px
    source:
      type: file
      config: ./tokens/typography.tokens.yaml
    output:
      directory: ./src/styles/tokens
      filename: typography
      formats: [css, json]
```

### 14.2 — Migrate all configs

Files to update:
- `packages/artx-website/artx.config.yaml` — change `type: yaml` → `type: file`
- `examples/minimal/artx.config.yaml` — same
- `examples/react/artx.config.yaml` — same
- `templates/default/artx.config.yaml` — same
- `templates/minimal/artx.config.yaml` — same
- `commands/init.rs` — update template strings

### 14.3 — Rename `$extensions.ds` → `$extensions.artx`

In ALL token YAML files:
```sh
find . -name "*.yaml" -path "*/tokens/*" -exec sed -i '' 's/\$extensions:/\$extensions:/; s/ds:/artx:/' {} \;
```

Also update:
- `crates/artx-source-yaml/src/models.rs` — struct field `ds` (if keeping temporarily)
- `crates/artx-source-yaml/src/loader.rs` — access patterns

### 14.4 — Test gate

```sh
cargo test --all
# Each migrated config should produce identical output via new pipeline
```

**Important:** If output differs, adjust `to_legacy_batch()` or `build_domain_new()` until it matches. The RENDERERS are unchanged — the only variable is how tokens enter them.

---

## Step 15: Remove `artx-source-yaml` Crate

Once ALL configs use `source.type: file`:

### 15.1 — Remove from workspace

In `packages/artx-cli/Cargo.toml`:
```toml
# Remove "crates/artx-source-yaml" from members list
members = [
    "crates/artx-core",
    "crates/artx-parser",
    "crates/artx-generate",
    "crates/artx-render-css",
    "crates/artx-render-scss",
    "crates/artx-render-js",
    "crates/artx-render-json",
    "crates/artx-cli",
]
```

### 15.2 — Remove dependency from CLI

In `crates/artx-cli/Cargo.toml`:
```toml
# Delete this line:
artx-source-yaml = { path = "../artx-source-yaml" }
```

### 15.3 — Remove imports from build.rs

Delete:
- `use artx_source_yaml::YamlSource;`
- The entire `build_domain_legacy()` function
- The `if domain.source.source_type == SourceType::File` branch (make new path the only path)
- `use crate::pipelines;`

### 15.4 — Remove pipeline module from CLI

Delete files:
- `crates/artx-cli/src/pipelines/mod.rs`
- `crates/artx-cli/src/pipelines/typography.rs`

Remove from `crates/artx-cli/src/main.rs`:
```rust
// Delete: mod pipelines;
```

### 15.5 — Delete the crate directory

```sh
rm -rf crates/artx-source-yaml/
```

### 15.6 — Remove `SourceType::Yaml` variant

In `config.rs`, simplify:
```rust
pub enum SourceType {
    File,   // Only option now (auto-detects JSON/YAML from extension)
    Figma,  // Future
}
```

Update `resolve_domain()`:
```rust
let source_type = match raw.source.source_type.as_str() {
    "figma" => SourceType::Figma,
    _ => SourceType::File,  // Everything is "file" now
};
```

### 15.7 — Test gate

```sh
cargo test --all  # Must compile cleanly with no artx-source-yaml
```

---

## Step 16: Remove Legacy Code from `artx-core`

### 16.1 — Remove `typography/compute.rs`

Delete:
- `crates/artx-core/src/domain/typography/compute.rs`
- `crates/artx-core/src/domain/typography/mod.rs`
- Remove `pub mod typography;` from `domain/mod.rs`

### 16.2 — Remove legacy models

In `crates/artx-core/src/domain/models.rs`, delete:
- `TypeDefinition` struct (lines 23-44)
- `TypographyInput` struct (lines 50-65)
- `ComputedToken` struct (lines 75-90)

Keep:
- `TokenScope` enum
- `Token` struct
- `TokenBatch` struct (and its `impl` block)

### 16.3 — Remove `ports/source.rs`

Delete `crates/artx-core/src/ports/source.rs` and remove from `ports/mod.rs`:
```rust
// Delete: pub mod source;
```

### 16.4 — Remove `ports/pipeline.rs`

Delete `crates/artx-core/src/ports/pipeline.rs` and remove from `ports/mod.rs`:
```rust
// Delete: pub mod pipeline;
```

### 16.5 — Remove serde derives from domain (optional but recommended)

In `models.rs`, change:
```rust
// Before:
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Token { ... }

// After:
#[derive(Debug, Clone)]
pub struct Token { ... }
```

Also remove `use serde::{Serialize, Deserialize};` and the `serde` dependency from `artx-core/Cargo.toml` if no longer needed.

**Warning:** Check if `convert.rs` uses `to_legacy_batch()` which calls `TokenBatch::new()`. If serde is removed from models, make sure nothing else serializes `Token`/`TokenBatch` directly. The `convert` command serializes `ResolvedTokenBatch` (from dtcg.rs), not `TokenBatch`.

### 16.6 — Test gate

```sh
cargo test --all  # Must pass with all legacy removed
# No tests should fail because:
# - typography/compute tests moved to artx-generate (step 4, already done)
# - source/pipeline ports have no tests of their own
# - renderers use Token/TokenBatch which are kept
```

---

## Step 17: Final Verification

### 17.1 — Full test suite

```sh
cd packages/artx-cli
cargo test --all
cargo clippy --all -- -D warnings  # No warnings
```

### 17.2 — Lint

```sh
cd /path/to/artx
pnpm lint
```

### 17.3 — Regression test

```sh
cd packages/artx-website
cargo run --quiet --manifest-path ../artx-cli/Cargo.toml -- build --dry-run > /tmp/artx-after.txt 2>/dev/null
diff /tmp/artx-regression-baseline.txt /tmp/artx-after.txt
# MUST be empty (identical output)
```

### 17.4 — Clean up nested target directory

```sh
rm -rf packages/artx-cli/crates/artx-core/target/  # 33MB leftover build artifact
```

### 17.5 — Verify workspace is minimal

Final workspace members should be:
```toml
[workspace]
resolver = "2"
members = [
    "crates/artx-core",
    "crates/artx-parser",
    "crates/artx-generate",
    "crates/artx-render-css",
    "crates/artx-render-scss",
    "crates/artx-render-js",
    "crates/artx-render-json",
    "crates/artx-cli",
]
```

---

## Key Technical Details

### Current Build Pipeline (OLD — to be removed)

```
artx.config.yaml (source.type: yaml)
    → pipelines::get_pipeline("typography")
    → TypographyPipeline.build()
        → YamlSource::load_typography()
            → reads typography.yaml + scales.yaml + breakpoints.yaml
            → resolves scale preset name → numeric ratio
            → extracts steps, responsive multipliers, line heights
        → compute_all()
            → base × scale^step × responsive[viewport]
            → returns Vec<ComputedToken>
        → converts to TokenBatch (Token per property per viewport)
    → renderer.render(&batch, &naming, &context)
```

### New Build Pipeline (target)

```
artx.config.yaml (source.type: file + optional generate:)
    → if generate config exists:
        → ScaleGenerator.generate()
        → write concrete DTCG tokens to source file
    → artx_parser::parse_file()
        → reads .tokens.json or .tokens.yaml
        → returns ResolvedTokenBatch (DTCG model)
    → artx_core::domain::resolver::resolve_batch()
        → resolves {aliases}, detects cycles
        → returns ResolvedTokenBatch (all values concrete)
    → to_legacy_batch()
        → converts DTCG ResolvedTokenBatch → models::TokenBatch
        → (bridge function — renderers accept TokenBatch)
    → renderer.render(&batch, &naming, &context)
```

### Critical Bridge: `to_legacy_batch()` in `dtcg.rs`

This function already exists (line 237 of `artx-core/src/domain/dtcg.rs`). It converts:
- `ResolvedToken.path` → splits at last `.` into `(group, name)`
- `ResolvedToken.value` → string representation (via match on TokenValue variants)
- `ResolvedToken.scope` → `TokenScope::Responsive { viewport }` or `Static`
- Property is hardcoded to `"value"` — **THIS NEEDS FIXING** for correct output

**Problem:** The old pipeline emits tokens with `property: "font-size"` and `property: "line-height"`. The current `to_legacy_batch()` sets `property: "value"` for everything. This means CSS output will use `--prefix-name-value-viewport` instead of `--prefix-name-font-size-viewport`.

**Fix:** The DTCG token path must encode the property, OR the generator must emit one token per property. The generator currently emits one token per step with `TokenValue::String(...)` — it needs to emit TWO tokens per step (font-size + line-height) matching what the old pipeline produces.

### What the Old Pipeline Emits (per type × viewport)

```rust
// From pipelines/typography.rs lines 47-67:
Token { name: "body-copy", group: "body", property: "font-size", value: "1.5rem", scope: Responsive { viewport: "sm" } }
Token { name: "body-copy", group: "body", property: "line-height", value: "1.50", scope: Responsive { viewport: "sm" } }
```

### What the New Pipeline Must Emit (identical)

The `artx-generate` crate OR the DTCG token file must produce tokens that, after passing through `to_legacy_batch()`, yield the same `Token` structs.

**Solution A (recommended):** Make the generator emit per-property tokens with paths like `typography.body-copy.font-size` and values like `DimensionValue { value: 1.5, unit: "rem" }`. Then update `to_legacy_batch()` to extract property from the last path segment:

```rust
// In to_legacy_batch():
let parts: Vec<&str> = t.path.split('.').collect();
let (group, name, property) = match parts.len() {
    3.. => (parts[0].to_string(), parts[1].to_string(), parts[parts.len()-1].to_string()),
    2 => (parts[0].to_string(), parts[1].to_string(), "value".to_string()),
    _ => (String::new(), t.path.clone(), "value".to_string()),
};
```

**Solution B:** Store property in `ResolvedToken.description` or a new field and map it in the bridge.

### Files That Must NOT Change (renderers)

These files should NOT be modified during steps 12-17:
- `crates/artx-render-css/src/lib.rs`
- `crates/artx-render-scss/src/lib.rs`
- `crates/artx-render-js/src/lib.rs`
- `crates/artx-render-json/src/lib.rs`
- `crates/artx-core/src/domain/naming.rs`

They already accept `&TokenBatch` and produce correct output. The only variable is ensuring the `TokenBatch` they receive is identical to what the old pipeline produces.

---

## Acceptance Criteria (All Must Pass)

1. `cargo test --all` — all tests green
2. `pnpm lint` — clean
3. `artx build --dry-run` output is byte-for-byte identical to baseline
4. `artx generate typography --stdout` produces valid DTCG YAML
5. `artx convert` works with generated files
6. `artx-source-yaml` crate is deleted
7. `domain/typography/compute.rs` is deleted
8. `pipelines/` module is deleted
9. `ports/source.rs` and `ports/pipeline.rs` are deleted
10. Workspace has exactly 8 crates (not 9)
11. No compiler warnings (run `cargo clippy`)

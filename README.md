# Artx

[![Version](https://img.shields.io/badge/version-1.1.0-blue?style=flat-square&color=FF6B35)](https://github.com/raynd/artx/releases/tag/v1.1.0)
[![License](https://img.shields.io/badge/license-MIT-green?style=flat-square&color=2DA44E)](./LICENSE)
[![Status](https://img.shields.io/badge/status-active-success?style=flat-square&color=28A745)](https://github.com/raynd/artx)
[![Rust](https://img.shields.io/badge/rust-1.70+-orange?style=flat-square&color=CE422B)](https://www.rust-lang.org/)

## Overview

**Artx** is a standards-first design token engine built with Rust. It generates production-ready design tokens from DTCG-compliant sources, enabling seamless token generation across multiple output formats while maintaining semantic consistency.

Whether you're managing design systems at scale or building a single-project token library, Artx provides the infrastructure to transform design decisions into code with minimal configuration and maximum reliability.

**Quick Links**: [Documentation](./docs/) | [GitHub Repository](https://github.com/raynd/artx) | [Examples](./examples/)

---

## Core Capabilities

### Token Processing

Artx processes design tokens through a hexagonal architecture that keeps business logic pure and independent from source/sink implementations. This ensures tokens are transformed consistently regardless of input format or output target.

- **DTCG 2025.10 Compliant** — Implements the official design token specification standard
- **Multi-domain architecture** — Manage tokens and UI components in a single unified engine
- **Alias resolution** — Intelligently resolve token references and transitive dependencies across domains
- **Responsive computation** — Automatically scale tokens based on breakpoints with mobile-first defaults
- **Typography scales** — Generate harmonious font scales using industry-standard ratios (major-third, perfect-fourth, augmented-fourth)

### Output Formats

Transform tokens into any format your stack needs. All formats derive from the same canonical source, guaranteeing consistency across CSS, JavaScript, and platform-specific targets.

- **CSS** — Custom properties and computed variables for modern browsers
- **SCSS** — SCSS variable definitions for pre-processed workflows
- **JavaScript** — ES module exports with tree-shake support
- **JSON** — Plain object format for programmatic access
- **Manifest** — Metadata files with semantic versioning information
- **Storybook** — Auto-generated interactive component galleries

### Input Sources

Source tokens from DTCG-compliant files, preset generators, or external systems like Figma. The adapter pattern means new sources can be added without modifying core logic.

- **YAML/JSON** — Local token files in DTCG format
- **Presets** — Built-in generators for typography scales and common patterns
- **Figma** — Direct API integration for design-system-as-code workflows (Phase 8)

### Developer Experience

Built for speed and reliability. Catch errors early, preview changes safely, and integrate seamlessly into existing CI/CD pipelines.

- **Fast builds** — Leverages Rust's performance for large token sets
- **Dry-run mode** — Preview generated output without modifying files
- **Validation** — Comprehensive error checking and schema validation
- **Responsive breakpoints** — Define named viewports with token aliases
- **Manifest-driven Storybook** — Zero-configuration story generation from metadata

---

## Getting Started

### Prerequisites

Before installing Artx, ensure you have the following tools available:

- **Node.js** 24.0.0 or later (for JavaScript tooling and scaffolding)
- **pnpm** 10.0.0 or later (performant package manager)
- **Rust** 1.70 or later (for CLI compilation and development)

### Installation Option 1: Scaffold a New Project

The fastest way to get started is using the Artx project scaffolder. This creates a pre-configured project with example tokens and all necessary configuration.

```bash
# Create a new Artx project
npx create-artx my-design-system
cd my-design-system

# Generate tokens
artx build

# Outputs generated to ./build/ directory
```

### Installation Option 2: Manual Setup

For integrating Artx into an existing project or customizing the configuration, follow these manual steps.

```bash
# Step 1: Install the CLI globally
npm install -g @artx/cli

# Step 2: Create configuration file
cat > artx.config.yaml << EOF
settings:
  prefix: "ds"
  output: ./build

domains:
  typography:
    source:
      type: yaml
      config: ./tokens/typography.yaml
    output:
      formats: [css, scss, js, json, manifest, storybook]
EOF

# Step 3: Create token directory and sample file
mkdir -p tokens
cat > tokens/typography.yaml << EOF
$type: typography
typography:
  body:
    $type: typography
    $value:
      fontSize: "1rem"
      fontWeight: 400
      lineHeight: 1.5
EOF

# Step 4: Generate tokens
artx build
```

---

## Command Reference

## Command Reference

### Token Generation Commands

These commands handle the core token generation workflow.

```bash
# Generate all configured tokens
artx build

# Generate tokens for a specific domain only
artx build typography

# Generate tokens in a specific output format
artx build typography --format css

# Preview generated output without writing to disk
artx build --dry-run

# Validate configuration and token syntax
artx validate

# Remove all generated output files
artx clean

# Initialize a new Artx project in the current directory
artx init
```

### Component Commands

Artx includes a component domain for managing UI component specifications and transformations.

```bash
# Build UI component specifications
artx component build

# Render components to specific frameworks (React, Handlebars, etc.)
artx component build --format react

# Validate component specifications against schema
artx component validate
```

---

## Configuration

## Configuration

### Configuration File Structure

The `artx.config.yaml` file is the central configuration point for all token generation settings. It defines sources, output formats, and naming conventions.

```yaml
settings:
  prefix: "ds" # Namespace prefix for all tokens (e.g., "ds-color-primary")
  output: ./build # Output directory for generated tokens

domains:
  typography:
    source:
      type: yaml # Source type: yaml, json, or figma (Phase 8)
      config: ./tokens/typography.yaml

    output:
      formats: # Output formats to generate
        - css
        - scss
        - js
        - json
        - manifest # Metadata and schema information
        - storybook # Interactive component stories

    naming:
      static: "{prefix}-{domain}-{name}-{viewport}"
      working: "{prefix}-{domain}-{name}"
```

### Token File Format (DTCG Specification)

Token files follow the DTCG 2025.10 standard. This example demonstrates typography tokens with responsive scaling.

```yaml
# ./tokens/typography.yaml

$type: typography

# Font family definitions
font:
  family:
    sans:
      $type: fontFamily
      $value: ["system-ui", "-apple-system", "sans-serif"]

# Typography component with responsive scaling
typography:
  body:
    $type: typography
    $value:
      fontFamily: "{font.family.sans}"
      fontSize: "1rem"
      fontWeight: 400
      lineHeight: 1.5

    # Responsive behavior and metadata
    $extensions:
      ds:
        scale: major-third # Scale ratio for responsive sizing
        step: 0 # Base scale step
        responsive:
          mobile: 1 # 1× multiplier at mobile viewport
          desktop: 1.125 # 1.125× multiplier at desktop viewport
```

---

## Documentation

### Full Documentation Portal

This README serves as a quick reference guide. For comprehensive documentation, detailed API specifications, architecture guides, and advanced usage patterns, consult the documentation app.

| Documentation Section                                       | Purpose                                                     |
| ----------------------------------------------------------- | ----------------------------------------------------------- |
| [Getting Started](./docs/src/content/docs/getting-started/) | Installation walkthrough and first token generation         |
| [Token Authoring](./docs/src/content/docs/tokens/)          | DTCG specification details, scales, responsive breakpoints  |
| [CLI Reference](./docs/src/content/docs/cli/)               | Complete command documentation and options                  |
| [Architecture Guide](./docs/src/content/docs/architecture/) | Hexagonal design patterns, domain structure, ports/adapters |
| [Examples & Templates](./examples/)                         | Reference implementations and starter projects              |

---

## Advanced Topics

## Advanced Topics

### Code Context Generation with code2prompt

The **code2prompt** tool generates optimized LLM prompts from the codebase. Use it for comprehensive code reviews, architectural analysis, documentation generation, and knowledge transfer.

#### Installation

Install code2prompt via Homebrew (recommended) or npm:

```bash
# macOS using Homebrew
brew install code2prompt

# Alternative: npm
npm install -g code2prompt

# Verify installation
code2prompt --version
```

#### Common Usage Patterns

```bash
# Generate full codebase context (approximately 526k tokens for Artx)
code2prompt .

# Filter to specific crate or module
code2prompt . --include "crates/domain/**" --exclude "crates/domain/**/tests"

# Include git history for PR context
code2prompt . --include-git-diff

# Save context to file for external use
code2prompt . > codebase-context.txt

# Generate with different token counting methods
code2prompt . --token-format gpt-4      # GPT-4 token counting
code2prompt . --token-format raw        # Character count only
```

#### Real-World Use Cases for Artx

1. **Code Review Context** — Understand the full codebase before reviewing a PR

   ```bash
   code2prompt . --include-git-diff > review-context.txt
   ```

2. **Architecture Discussion** — Generate focused context for specific domains

   ```bash
   code2prompt . --include "crates/domain/**" --include "crates/ports/**"
   ```

3. **Documentation and Training** — Create comprehensive training data for LLMs

   ```bash
   code2prompt . --token-format gpt-4 > training-data.txt
   ```

4. **Phase 8 (Figma Integration)** — Generate implementation context for new adapter
   ```bash
   code2prompt . --include "crates/adapters/inbound/**" --include-git-diff
   ```

### Project Structure

Understanding the directory layout helps navigate the codebase and identify where changes belong.

```
artx/
├── packages/artx-cli/           # Main Rust CLI implementation
│   └── crates/
│       ├── domain/              # Pure business logic (2 independent domains)
│       │                         # - typography domain
│       │                         # - components domain
│       ├── ports/               # Input/output contracts (inbound/outbound)
│       ├── adapters/            # Concrete implementations of ports
│       │   ├── inbound/         # Token source adapters (YAML, JSON, Figma)
│       │   └── outbound/        # Output format adapters (CSS, JS, Storybook)
│       └── cli/                 # CLI composition and dependency injection
│
├── packages/artx-create/        # TypeScript project scaffolder
│
├── docs/                        # Starlight documentation app
│
├── examples/                    # Reference implementations and templates
│   ├── minimal/                 # Minimal example (no Storybook)
│   └── storybook-dtcg/          # Full example with Storybook integration
│
├── .prompt/                       # AI agent context and planning documents
│    ├── context.md               # Current architecture and state
│    ├── codebase-summary.md      # System design & crate map
│    └── active-task.md           # Roadmap, plans, and implementation tracker
│
└── .husky/                      # Git hooks configuration
    ├── pre-commit              # Runs linting and tests before commit
    └── pre-push                # Validates conventional commits before push
```

---

## Development Workflow

## Development Workflow

### Environment Setup

Ensure your development environment meets the minimum requirements.

```bash
# Check Node.js version (need 24.0.0+)
node --version

# Check pnpm version (need 10.0.0+)
pnpm --version

# Check Rust version (need 1.70+)
rustc --version

# Install dependencies
pnpm install

# Run all tests
pnpm test

# Run Rust tests specifically
cd packages/artx-cli
cargo test --workspace

# Start example project with Storybook
cd examples/storybook-dtcg
pnpm dev
```

### Git Hooks and Pre-commit Validation

The project uses **Husky** to enforce code quality and consistency standards automatically on every commit.

#### Validation Checks

Each commit runs through a two-stage validation process:

- **Stage 1: Linting** — Biome checks code formatting for JavaScript, TypeScript, JSON, Markdown, CSS, and SCSS (~30-60 seconds)
- **Stage 2: Testing** — Cargo runs all Rust tests to ensure functionality (~2-3 minutes)
- **Conventional Commits** — Commit messages must follow conventional commit format (feat, fix, chore, docs, etc.)
- **Branch Naming** — Branches must follow GitHub Flow patterns (feature/_, fix/_, main)

#### Bypass Hooks (Emergency Only)

In rare cases where you need to bypass validation:

```bash
# Skip all checks (not recommended)
git commit --no-verify

# Note: This should only be used for emergency hotfixes. Pre-push validation still occurs.
```

#### Conventional Commit Reference

Commits must follow this format:

```
<type>(<scope>): <subject>

<body>

<footer>
```

Valid types: `feat`, `fix`, `chore`, `docs`, `style`, `refactor`, `perf`, `test`, `ci`, `revert`

Examples:

```bash
git commit -m "feat(tokens): add color domain support"
git commit -m "fix(storybook): resolve CSS variable rendering issue"
git commit -m "chore(deps): update biome to 1.8.0"
```

---

## Contributing

### Branch Strategy and Workflow

The project follows GitHub Flow for consistency and safety.

#### Branch Types

- **`main`** — Production-ready branch (protected, requires PR review)
- **`feature/*`** — New features (e.g., `feature/shadow-tokens`)
- **`fix/*`** — Bug fixes (e.g., `fix/css-variable-scope`)

#### Contribution Workflow

```bash
# Step 1: Create a feature or fix branch
git checkout -b feature/my-new-feature

# Step 2: Make changes and commit with conventional format
git add .
git commit -m "feat: describe your change clearly"

# Step 3: Push branch and create a pull request
git push origin feature/my-new-feature

# Step 4: After merge, clean up local branch
git checkout main
git pull origin main
git branch -d feature/my-new-feature
```

### Code Review Guidelines

- All changes require at least one code review before merging
- Automated checks (linting, tests) must pass
- Commit messages must follow conventional commit format
- New features should include documentation updates

---

## Roadmap

## Roadmap

### Release v1.0 – v1.1 (Complete)

All phases through v1.1 have been successfully completed and released.

- [x] Typography domain with responsive scales
- [x] Component domain with AST structure and renderers
- [x] Multiple output formats (CSS, SCSS, JavaScript, JSON, Manifest, Storybook)
- [x] DTCG 2025.10 specification compliance
- [x] Hexagonal architecture with clean separation of concerns
- [x] Pre-commit validation (automatic linting and test execution)
- [x] Conventional commit enforcement
- [x] code2prompt integration for LLM-friendly context generation
- [x] Production-ready CLI and scaffolding tools

### Version 1.1+ (In Progress)

#### Phase 8: Figma Integration

Direct API integration with Figma for design-system-as-code workflows. Enables seamless syncing of design tokens from Figma directly into your token pipeline.

**Scope:**

- Figma API client for variable fetching (OAuth + personal access token support)
- Automatic type mapping (Figma types to DTCG specification)
- Alias resolution and circular reference detection
- DTCG JSON output generation
- CLI command: `artx fetch --source figma`
- Comprehensive error handling and validation
- Full test coverage and documentation

**Timeline:** 15–20 days

**Additional Resources:** [Phase 8 Implementation Plan](.prompt/active-task.md)

### Future Roadmap (Version 1.2+)

Features planned for later releases:

- Colors domain (comprehensive color system management)
- Spacing domain (scale-based spacing tokens)
- Animation tokens (duration, easing, timing)
- Advanced Figma features (design specs, component variants, documentation)
- Webhook support for real-time token synchronization
- Multi-file Figma workspace support

---

## Resources

### Getting Help

- **Documentation** — Comprehensive guides and API reference at [./docs/](./docs/)
- **Issues** — Report bugs or request features on [GitHub Issues](https://github.com/raynd/artx/issues)
- **Discussions** — Ask questions and share ideas on [GitHub Discussions](https://github.com/raynd/artx/discussions)
- **Examples** — Reference implementations in [./examples/](./examples/)

### Related Projects

- **DTCG Specification** — [Official Design Token Community Group Standard](https://design-tokens.github.io/community-group/format/)
- **Figma API** — [Figma REST API Documentation](https://www.figma.com/developers/api)
- **Storybook** — [Component documentation and testing platform](https://storybook.js.org/)

---

## License

Artx is released under the MIT License. See [LICENSE](./LICENSE) for details.

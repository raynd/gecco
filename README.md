# Artx

> **Standards-first design token engine** — Rust-powered CLI for generating production-ready design tokens from DTCG-compliant sources.

**v1.1.0** | [Docs](./docs/) | [GitHub](https://github.com/raynd/artx)

---

## ✨ Features

### Core Capabilities
- ✅ **DTCG 2025.10 Compliant** — Follow the official design token specification
- ✅ **Multi-domain architecture** — Tokens and components in one engine
- ✅ **Responsive token computation** — Mobile-first scaling with breakpoints
- ✅ **Typography scales** — Modular scale ratios (major-third, perfect-fourth, etc.)
- ✅ **Alias resolution** — Token references and transitive dependencies
- ✅ **Hexagonal architecture** — Clean, testable, extensible design

### Output Formats
- ✅ **CSS** — Custom properties (CSS variables)
- ✅ **SCSS** — Variable definitions
- ✅ **JavaScript** — ES module exports
- ✅ **JSON** — Plain object/map format
- ✅ **Manifest** — Metadata + semantic versioning
- ✅ **Storybook** — Interactive story generation

### Input Sources
- ✅ **YAML/JSON** — Token files (DTCG format)
- ✅ **Presets** — Built-in typography scale generators
- ✅ **Figma** — API integration (Phase 8, coming soon)

### Developer Experience
- ✅ **Fast builds** — Rust performance for large token sets
- ✅ **Dry-run mode** — Preview output without writing
- ✅ **Validation** — Catch errors early
- ✅ **Responsive breakpoints** — Named viewports + aliases
- ✅ **Manifest-driven Storybook** — Zero-config story generation

---

## 🚀 Quick Start

### Option 1: Scaffold a New Project

```bash
# Create and initialize project
npx create-artx my-design-system
cd my-design-system

# Generate tokens
artx build

# Output in ./build/
```

### Option 2: Manual Setup

```bash
# 1. Install CLI
npm install -g @artx/cli

# 2. Create config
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

# 3. Add token file
mkdir tokens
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

# 4. Generate
artx build
```

---

## 📋 CLI Commands

### Core Commands

```bash
# Generate all tokens
artx build

# Generate specific domain
artx build typography

# Generate specific format
artx build typography --format css

# Preview without writing files
artx build --dry-run

# Validate configuration and tokens
artx validate

# Clean generated files
artx clean

# Initialize new project
artx init
```

### Component Commands

```bash
# Build UI components
artx component build

# Render components to React/Handlebars
artx component build --format react

# Validate component specs
artx component validate
```

---

## ⚙️ Configuration

### `artx.config.yaml`

```yaml
settings:
  prefix: "ds"              # Token prefix (e.g., "ds-color-primary")
  output: ./build           # Output directory

domains:
  typography:
    source:
      type: yaml            # Source type: yaml, json, figma (Phase 8)
      config: ./tokens/typography.yaml
    
    output:
      formats:              # Renderers to generate
        - css
        - scss
        - js
        - json
        - manifest          # Metadata + schema
        - storybook         # Interactive stories
    
    naming:
      static: "{prefix}-{domain}-{name}-{viewport}"
      working: "{prefix}-{domain}-{name}"
```

### Token File (DTCG Format)

```yaml
# ./tokens/typography.yaml
$type: typography

font:
  family:
    sans:
      $type: fontFamily
      $value: ["system-ui", "sans-serif"]

typography:
  body:
    $type: typography
    $value:
      fontFamily: "{font.family.sans}"
      fontSize: "1rem"
      fontWeight: 400
      lineHeight: 1.5
    
    # Responsive scaling
    $extensions:
      ds:
        scale: major-third    # 1.25 ratio
        step: 0               # Base size
        responsive:
          mobile: 1           # 1× at mobile
          desktop: 1.125      # 1.125× at desktop
```

---

## 🔍 Full Documentation

> **This README is a quick dive-in.** For comprehensive guides, API reference, and architecture details, see the **[documentation app](./docs/)**.

| Section | Link | Purpose |
|---------|------|---------|
| **Getting Started** | [docs/getting-started/](./docs/src/content/docs/getting-started/) | Installation, setup, first token |
| **Token Authoring** | [docs/tokens/](./docs/src/content/docs/tokens/) | DTCG format, scales, breakpoints |
| **CLI Reference** | [docs/cli/](./docs/src/content/docs/cli/) | All commands and options |
| **Architecture** | [docs/architecture/](./docs/src/content/docs/architecture/) | Hexagonal design, ports/adapters |
| **Examples** | [examples/](./examples/) | Reference implementations |

---

## 🛠️ Context Generation with code2prompt

**code2prompt** generates optimized LLM prompts from the codebase for code reviews, documentation, and architectural decisions.

### Installation

```bash
# macOS (Homebrew)
brew install code2prompt

# Other platforms
npm install -g code2prompt
```

### Usage

```bash
# Generate full codebase context (526k tokens)
code2prompt .

# Filter to specific paths
code2prompt . --include "src/**/*.rs" --exclude "tests/**"

# Include git diffs (for PR context)
code2prompt . --include-git-diff

# Save to file
code2prompt . > repo-context.txt

# Different token formats
code2prompt . --token-format gpt-4
code2prompt . --token-format raw
```

### Use Cases for Artx

1. **Code reviews** — Generate context before review
   ```bash
   code2prompt . --include-git-diff > pr-context.txt
   ```

2. **Architecture discussions** — Focus on specific crates
   ```bash
   code2prompt . --include "crates/domain/**" --include "crates/ports/**"
   ```

3. **Documentation** — Create training data for LLMs
   ```bash
   code2prompt . --token-format gpt-4 > docs-training.txt
   ```

4. **Phase 8 (Figma adapter)** — Generate Figma integration context
   ```bash
   code2prompt . --include "crates/adapters/inbound/**" --include-git-diff
   ```

---

## 🏗️ Project Layout

```
artx/
├── packages/artx-cli/           # Rust token CLI
│   └── crates/
│       ├── domain/              # Pure business logic (2 domains)
│       ├── ports/               # Contracts (inbound/outbound)
│       ├── adapters/            # Implementations
│       │   ├── inbound/         # Token sources
│       │   └── outbound/        # Renderers + sinks
│       └── cli/                 # CLI composition root
│
├── packages/artx-create/        # TypeScript scaffolder
│
├── packages/artx-website/       # Public landing page
│
├── docs/                        # Starlight documentation app
│
├── examples/                    # Reference projects
│   ├── minimal/                 # Tiny example
│   └── storybook-dtcg/          # Full Storybook setup
│
├── .prompt/                     # Agent context & plans
│   ├── context.md               # Current state
│   ├── knowledge/architecture/  # System design docs
│   └── knowledge/plans/         # Figma integration plan
│
└── .husky/                      # Git hooks (tests + linting)
```

---

## 🧪 Development

### Prerequisites

```bash
node --version      # >= 24.0.0
pnpm --version      # >= 10.0.0
rustc --version     # >= 1.70
```

### Setup

```bash
# Install dependencies
pnpm install

# Run all tests
pnpm test

# Run Rust tests (CLI)
cd packages/artx-cli
cargo test --workspace

# Start Storybook example
cd examples/storybook-dtcg
pnpm dev
```

### Pre-commit Checks

The project uses **Husky** hooks to validate commits:

- ✅ **Linting** — Biome format checking (JS/TS/JSON/MD/CSS/SCSS)
- ✅ **Rust tests** — All cargo tests pass
- ✅ **Conventional commits** — Commit message validation
- ✅ **Branch naming** — GitHub Flow (feature/*, fix/*, main)

Hooks run automatically. To bypass (emergency only):
```bash
git commit --no-verify
```

---

## 📖 Contributing

### Branch Strategy

- **`main`** — Always deployable (protected)
- **`feature/*`** — New features (e.g., `feature/shadow-tokens`)
- **`fix/*`** — Bug fixes (e.g., `fix/css-validation`)

### Workflow

```bash
# 1. Create branch
git checkout -b feature/my-feature

# 2. Commit with conventional format
git commit -m "feat: describe change"   # feat, fix, chore, docs, etc.

# 3. Push and create PR
git push origin feature/my-feature

# 4. After merge, cleanup
git checkout main
git pull origin main
git branch -d feature/my-feature
```

### Conventional Commit Types

- `feat` — New feature
- `fix` — Bug fix
- `chore` — Build, dependencies, tooling
- `docs` — Documentation
- `style` — Formatting (no code change)
- `refactor` — Code refactor
- `perf` — Performance
- `test` — Tests only
- `ci` — CI/CD configuration

---

## 🗺️ Roadmap

### ✅ Completed (v1.0–v1.1)
- [x] Typography domain with responsive scales
- [x] Component domain (AST + renderers)
- [x] CSS, SCSS, JS, JSON, Manifest, Storybook outputs
- [x] DTCG 2025.10 compliance
- [x] Hexagonal architecture
- [x] Pre-commit validation (tests + linting)
- [x] code2prompt integration

### 🔄 In Progress (v1.1+)
- [ ] **Phase 8: Figma integration** (15–20 days)
  - Figma API client for variable fetching
  - Figma → DTCG transformation
  - `artx fetch --source figma` command
  - See: [.prompt/knowledge/plans/figma-integration.md](.prompt/knowledge/plans/figma-integration.md)

### 📅 Future (v1.2+)
- [ ] Colors domain
- [ ] Spacing domain
- [ ] Animation tokens
- [ ] More Figma features (design specs, components)
- [ ] API webhook support

---

## 📄 License

MIT — See [LICENSE](./LICENSE)

---

## 🤝 Support

- 📚 **Documentation**: [./docs/](./docs/)
- 🐛 **Issues**: [GitHub Issues](https://github.com/raynd/artx/issues)
- 💬 **Discussions**: [GitHub Discussions](https://github.com/raynd/artx/discussions)

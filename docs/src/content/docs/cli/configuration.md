---
title: Configuration
description: Configure the Nova CLI with nova.config.yaml.
---

Nova reads configuration from `nova.config.yaml` in the current directory.

## Configuration File

```yaml
# nova.config.yaml

typo:
  # Input files
  config: ../foundation/typography/src/typography.yaml
  scales: ../foundation/typography/src/scales.yaml
  breakpoints: ../foundation/breakpoints/src/breakpoints.yaml
  
  # Output
  output: ../foundation/typography/build
  filename: typo
  
  # Token naming
  prefix: ds
  subject: type
  naming:
    static: "{prefix}-{subject}-{name}-{property}-{viewport}"
    working: "{prefix}-{subject}-{name}-{property}"
```

## Options

### Input Files

| Option | Description |
|--------|-------------|
| `config` | Path to typography YAML (token definitions) |
| `scales` | Path to modular scale presets |
| `breakpoints` | Path to breakpoint definitions |

Paths are **relative to the config file location**.

### Output

| Option | Description | Default |
|--------|-------------|---------|
| `output` | Output directory | `./build` |
| `filename` | Output filename (without extension) | `tokens` |

Output files are organized by format:

```
{output}/
├── css/{filename}.css
├── scss/{filename}.scss
├── js/{filename}.mjs
└── json/{filename}.json
```

### Token Naming

| Option | Description | Default |
|--------|-------------|---------|
| `prefix` | Namespace prefix | `ds` |
| `subject` | Domain identifier | `type` |
| `naming.static` | Pattern for viewport-specific tokens | `{prefix}-{subject}-{name}-{property}-{viewport}` |
| `naming.working` | Pattern for responsive tokens | `{prefix}-{subject}-{name}-{property}` |

### Naming Placeholders

| Placeholder | Description | Example |
|-------------|-------------|---------|
| `{prefix}` | Namespace prefix | `ds` |
| `{subject}` | Domain identifier | `type` |
| `{name}` | Token name | `body-copy` |
| `{property}` | CSS property | `font-size` |
| `{viewport}` | Viewport name | `vps` |
| `{group}` | Token group | `body` |

### Example Output

With default naming:

```css
/* Static tokens */
--ds-type-body-copy-font-size-vps: 1.5rem;
--ds-type-body-copy-font-size-vpxxl: 1.7rem;

/* Working tokens */
--ds-type-body-copy-font-size: var(--ds-type-body-copy-font-size-vps);
```

## Multiple Domains

Future configuration will support multiple domains:

```yaml
# Future: multiple domains
typo:
  config: ../foundation/typography/src/typography.yaml
  # ...

colors:
  config: ../foundation/colors/src/colors.yaml
  output: ../foundation/colors/build
  filename: colors

spacing:
  config: ../foundation/spacing/src/spacing.yaml
  output: ../foundation/spacing/build
  filename: spacing
```

## Environment Variables

Nova supports environment variable substitution (coming soon):

```yaml
typo:
  output: ${OUTPUT_DIR:-../foundation/typography/build}
```

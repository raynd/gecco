import { readdir, readFile, stat } from 'node:fs/promises';
import { dirname, extname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import Handlebars from 'handlebars';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

/**
 * Represents a template file to be processed
 */
export interface TemplateFile {
  /** Path relative to the template directory */
  sourcePath: string;
  /** Path where the file will be written (relative to project root) */
  outputPath: string;
  /** Raw content of the template file */
  content: string;
  /** Whether this file should be processed with Handlebars */
  isHandlebars: boolean;
}

/**
 * Finds the templates directory, handling both development and installed scenarios
 */
async function findTemplatesDir(): Promise<string> {
  const possiblePaths = [
    join(__dirname, '..', '..', '..', 'templates'),
    join(__dirname, '..', 'templates'),
    join(__dirname, '..', '..', 'templates'),
  ];

  for (const templatesPath of possiblePaths) {
    try {
      const stats = await stat(templatesPath);
      if (stats.isDirectory()) {
        return templatesPath;
      }
    } catch {
      // Path doesn't exist, try next
    }
  }

  throw new Error('Templates directory not found. Using inline templates.');
}

/**
 * Recursively reads all files in a directory
 */
async function readDirRecursive(
  dir: string,
  basePath = '',
): Promise<Array<{ path: string; content: string }>> {
  const entries = await readdir(dir, { withFileTypes: true });
  const files: Array<{ path: string; content: string }> = [];

  for (const entry of entries) {
    const fullPath = join(dir, entry.name);
    const relativePath = join(basePath, entry.name);

    if (entry.isDirectory()) {
      const subFiles = await readDirRecursive(fullPath, relativePath);
      files.push(...subFiles);
    } else if (entry.isFile()) {
      const content = await readFile(fullPath, 'utf-8');
      files.push({ path: relativePath, content });
    }
  }

  return files;
}

/**
 * Inline template definitions - DTCG-compliant
 * Format: https://www.designtokens.org/tr/2025.10/format/
 */
function getInlineTemplates(template: string): TemplateFile[] {
  const isDefault = template === 'default';
  const isNoTemplate = template === 'none';

  if (isNoTemplate) {
    return [
      {
        sourcePath: 'package.json.hbs',
        outputPath: 'package.json',
        isHandlebars: true,
        content: `{
  "name": "{{projectName}}",
  "version": "0.1.0",
  "private": true,
  "scripts": {
    "build": "artx build",
    "validate": "artx validate",
    "clean": "artx clean"
  },
  "devDependencies": {
    "@raynd/artx-cli": "^{{cliVersion}}"
  }
}
`,
      },
      {
        sourcePath: 'artx.config.yaml.hbs',
        outputPath: 'artx.config.yaml',
        isHandlebars: true,
        content: `# Artx Configuration
# Bring your own token source and update the paths below.
# See: https://github.com/raynd/artx

version: 1

settings:
  prefix: "{{tokenPrefix}}"

domains:
  # typography:
  #   source:
  #     type: file
  #     config: ./tokens/typography.tokens.yaml
  #   output:
  #     directory: ./build/typography
  #     filename: tokens
  #     formats: [css, scss, js, json]
  #   subject: type
`,
      },
      {
        sourcePath: 'README.md.hbs',
        outputPath: 'README.md',
        isHandlebars: true,
        content: `# {{projectName}}

Artx project scaffolded without starter tokens.

## Quick Start

\`\`\`bash
npm install
npm run validate
\`\`\`

## Next Steps

1. Add your own token source files.
2. Update \`artx.config.yaml\` with the correct input paths.
3. Run \`npm run build\` when your tokens are ready.

## Token Prefix

Generated CSS custom properties use the \`--{{tokenPrefix}}-\` prefix.
`,
      },
      {
        sourcePath: '.gitignore',
        outputPath: '.gitignore',
        isHandlebars: false,
        content: `# Build output
/build/

# Dependencies
/node_modules/

# GitHub Packages authentication (contains sensitive PAT)
.npmrc

# Editor
.idea/
.vscode/
*.swp
*.swo

# OS
.DS_Store
Thumbs.db

# Logs
*.log
npm-debug.log*
`,
      },
      {
        sourcePath: '.npmrc.example',
        outputPath: '.npmrc.example',
        isHandlebars: false,
        content: `# GitHub Packages Configuration
#
# If you're using @raynd packages from GitHub Packages, configure your registry here:
#
# 1. Generate a Personal Access Token (PAT) at: https://github.com/settings/tokens
#    - Scopes needed: read:packages
#
# 2. Replace <YOUR_GITHUB_TOKEN> below with your PAT
#
# 3. Uncomment the lines below (remove the #)

# @raynd:registry=https://npm.pkg.github.com
# //npm.pkg.github.com/:_authToken=<YOUR_GITHUB_TOKEN>

# Alternative: Set the token as an environment variable
# export NPM_TOKEN=<YOUR_GITHUB_TOKEN>
# Then use npm config set //npm.pkg.github.com/:_authToken $NPM_TOKEN
`,
      },
    ];
  }

  const baseTemplates: TemplateFile[] = [
    {
      sourcePath: 'package.json.hbs',
      outputPath: 'package.json',
      isHandlebars: true,
      content: `{
  "name": "{{projectName}}",
  "version": "0.1.0",
  "private": true,
  "description": "Design system built with Artx",
  "type": "module",
  "scripts": {
    "build": "artx build",
    "validate": "artx validate",
    "clean": "artx clean"
  },
  "devDependencies": {
    "@raynd/artx-cli": "^{{cliVersion}}"
  }
}
`,
    },
    {
      sourcePath: 'artx.config.yaml.hbs',
      outputPath: 'artx.config.yaml',
      isHandlebars: true,
      content: isDefault
        ? `# Artx Configuration
# See: https://github.com/raynd/artx

version: 1

settings:
  prefix: "{{tokenPrefix}}"

domains:
  typography:
    source:
      type: file
      config: ./tokens/typography.tokens.yaml
      scales: ./tokens/scales.yaml
      breakpoints: ./tokens/breakpoints.yaml
    output:
      directory: ./build/typography
      filename: tokens
      formats: [css, scss, js, json]
{{#if hasOutputPaths}}
      paths:
{{#if outputPaths.typography.css}}
        css: "{{outputPaths.typography.css}}"
{{/if}}
{{#if outputPaths.typography.scss}}
        scss: "{{outputPaths.typography.scss}}"
{{/if}}
{{#if outputPaths.typography.js}}
        js: "{{outputPaths.typography.js}}"
{{/if}}
{{#if outputPaths.typography.json}}
        json: "{{outputPaths.typography.json}}"
{{/if}}
{{/if}}
    naming:
      static: "{prefix}-type-{name}-{property}-{viewport}"
      working: "{prefix}-type-{name}-{property}"
    subject: type
`
        : `# Artx Configuration (Minimal)
# See: https://github.com/raynd/artx

version: 1

settings:
  prefix: "{{tokenPrefix}}"

domains:
  typography:
    source:
      type: file
      config: ./tokens/typography.tokens.yaml
    output:
      directory: ./build
      filename: tokens
      formats: [css]
{{#if hasOutputPaths}}
      paths:
{{#if outputPaths.typography.css}}
        css: "{{outputPaths.typography.css}}"
{{/if}}
{{#if outputPaths.typography.json}}
        json: "{{outputPaths.typography.json}}"
{{/if}}
{{/if}}
    subject: type
`,
    },
    {
      sourcePath: 'README.md.hbs',
      outputPath: 'README.md',
      isHandlebars: true,
      content: `# {{projectName}}

A design system built with [Artx](https://github.com/raynd/artx).

## Quick Start

\`\`\`bash
# Install dependencies
npm install

# Build design tokens
npm run build

# Validate configuration
npm run validate
\`\`\`

## Structure

\`\`\`
{{projectName}}/
├── tokens/
│   ├── typography.tokens.yaml${
        isDefault
          ? `
│   ├── scales.yaml
│   └── breakpoints.yaml`
          : ''
      }
├── build/              # Generated output
└── artx.config.yaml
\`\`\`

## Output

Generated tokens are in \`./build/\`:

${
  isDefault
    ? `- \`build/typography/css/tokens.css\`
- \`build/typography/scss/tokens.scss\`
- \`build/typography/js/tokens.mjs\`
- \`build/typography/json/tokens.json\``
    : '- `build/css/tokens.css`'
}

## Token Prefix

All CSS custom properties are prefixed with \`--{{tokenPrefix}}-\`.

Example: \`--{{tokenPrefix}}-type-body-font-size\`

## DTCG Compliance

Token files follow the [Design Tokens Community Group specification](https://www.designtokens.org/tr/2025.10/format/).

## Learn More

- [Artx Documentation](https://artx.dev)
- [GitHub Repository](https://github.com/raynd/artx)
`,
    },
    {
      sourcePath: '.gitignore',
      outputPath: '.gitignore',
      isHandlebars: false,
      content: `# Build output
/build/

# Dependencies
/node_modules/

# GitHub Packages authentication (contains sensitive PAT)
.npmrc

# Editor
.idea/
.vscode/
*.swp
*.swo

# OS
.DS_Store
Thumbs.db

# Logs
*.log
npm-debug.log*
`,
    },
  ];

  if (isDefault) {
    baseTemplates.push(
      {
        sourcePath: 'tokens/typography.tokens.yaml',
        outputPath: 'tokens/typography.tokens.yaml',
        isHandlebars: false,
        content: `# Typography Tokens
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
`,
      },
      {
        sourcePath: 'tokens/scales.yaml',
        outputPath: 'tokens/scales.yaml',
        isHandlebars: false,
        content: `# Scale Tokens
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
`,
      },
      {
        sourcePath: 'tokens/breakpoints.yaml',
        outputPath: 'tokens/breakpoints.yaml',
        isHandlebars: false,
        content: `# Breakpoint Tokens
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
`,
      },
    );
  } else {
    baseTemplates.push({
      sourcePath: 'tokens/typography.tokens.yaml',
      outputPath: 'tokens/typography.tokens.yaml',
      isHandlebars: false,
      content: `# Typography Tokens (Minimal)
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
`,
    });
  }

  return baseTemplates;
}

/**
 * Gets all template files for a given template type
 */
export async function getTemplateFiles(template: string): Promise<TemplateFile[]> {
  try {
    const templatesDir = await findTemplatesDir();
    const templateDir = join(templatesDir, template);

    try {
      await stat(templateDir);
    } catch {
      return getInlineTemplates(template);
    }

    const files = await readDirRecursive(templateDir);

    return files.map(({ path, content }) => {
      const isHandlebars = extname(path) === '.hbs';
      const outputPath = isHandlebars ? path.slice(0, -4) : path;

      return {
        sourcePath: path,
        outputPath,
        content,
        isHandlebars,
      };
    });
  } catch {
    return getInlineTemplates(template);
  }
}

/**
 * Register custom Handlebars helpers
 */
function registerHelpers(): void {
  Handlebars.registerHelper('eq', (a: unknown, b: unknown): boolean => a === b);
}

registerHelpers();

/**
 * Processes a template file with Handlebars
 */
export function processTemplate(file: TemplateFile, context: Record<string, unknown>): string {
  if (!file.isHandlebars) {
    return file.content;
  }

  const template = Handlebars.compile(file.content);
  return template(context);
}

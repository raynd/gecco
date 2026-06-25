#!/usr/bin/env node

import { parseArgs } from 'node:util';
import * as p from '@clack/prompts';
import pc from 'picocolors';
import {
  getProjectNamePrompt,
  getTemplatePrompt,
  getTokenPrefixPrompt,
  type ProjectOptions,
  type TemplateType,
  VALID_TEMPLATES,
  validateTokenPrefix,
} from './prompts.js';
import { scaffoldProject } from './scaffold.js';

/**
 * CLI argument configuration using Node.js built-in parseArgs
 */
const CLI_OPTIONS = {
  template: {
    type: 'string' as const,
    short: 't',
    description: 'Template to use (default, minimal, default-json, minimal-json, none)',
  },
  'no-template': {
    type: 'boolean' as const,
    description: 'Scaffold config/scripts only without token files',
  },
  prefix: {
    type: 'string' as const,
    short: 'p',
    description: 'CSS custom property prefix',
  },
  cwd: {
    type: 'boolean' as const,
    description: 'Scaffold in current directory (default: true)',
  },
  help: {
    type: 'boolean' as const,
    short: 'h',
    description: 'Show help message',
  },
  version: {
    type: 'boolean' as const,
    short: 'v',
    description: 'Show version number',
  },
};

/**
 * Display usage help
 */
function showHelp(): void {
  console.log(`
${pc.bold('Usage:')} artx-create [options]

${pc.bold('Options:')}
  -t, --template <type>  Template to use (${VALID_TEMPLATES.join(', ')}) [default: "default"]
  --no-template          Scaffold config/scripts only without token files
  -p, --prefix <prefix>  CSS custom property prefix [default: "ds"]
  --cwd                  Scaffold in current directory [default: true]
  -h, --help             Show this help message
  -v, --version          Show version number

${pc.bold('Examples:')}
  ${pc.dim('# Interactive mode (scaffolds in current directory)')}
  $ pnpm dlx @raynd/artx-create

  ${pc.dim('# Non-interactive mode with options')}
  $ pnpm dlx @raynd/artx-create --template default --prefix ds
  $ pnpm dlx @raynd/artx-create -t minimal -p acme
  $ pnpm dlx @raynd/artx-create -t default-json -p ds
  $ pnpm dlx @raynd/artx-create --no-template -p ds
`);
}

/**
 * Display version
 */
function showVersion(): void {
  // Version is managed in package.json
  console.log('0.6.17');
}

/**
 * Check if running in a TTY (interactive terminal)
 */
function isTTY(): boolean {
  return process.stdin.isTTY === true && process.stdout.isTTY === true;
}

/**
 * Validate template argument
 */
function validateTemplate(value: string): string | undefined {
  if (!VALID_TEMPLATES.includes(value as TemplateType)) {
    return `Invalid template "${value}". Valid options: ${VALID_TEMPLATES.join(', ')}`;
  }
  return undefined;
}

/**
 * Parse and validate CLI arguments
 */
interface ParsedArgs {
  template?: string;
  prefix?: string;
  cwd: boolean;
  noTemplate: boolean;
  help: boolean;
  version: boolean;
}

function parseCliArgs(): ParsedArgs {
  try {
    const { values } = parseArgs({
      options: CLI_OPTIONS,
      allowPositionals: false,
      strict: true,
    });

    return {
      template: values.template,
      prefix: values.prefix,
      cwd: values.cwd ?? true,
      noTemplate: values['no-template'] ?? false,
      help: values.help ?? false,
      version: values.version ?? false,
    };
  } catch (error) {
    if (error instanceof Error) {
      console.error(pc.red(`Error: ${error.message}`));
    }
    showHelp();
    process.exit(1);
  }
}

/**
 * Run in non-interactive mode with CLI arguments
 */
async function runNonInteractive(template: TemplateType, prefix: string): Promise<void> {
  // Validate all arguments
  const templateError = validateTemplate(template);
  if (templateError) {
    console.error(pc.red(`Error: ${templateError}`));
    process.exit(1);
  }

  const prefixError = validateTokenPrefix(prefix);
  if (prefixError) {
    console.error(pc.red(`Error: ${prefixError}`));
    process.exit(1);
  }

  const options: ProjectOptions = {
    projectName: '.',
    template,
    tokenPrefix: prefix,
  };

  console.log(pc.cyan('Creating Artx project in current directory...'));

  try {
    await scaffoldProject(options);
    console.log(pc.green('✓ Project created successfully!'));
    console.log();
    console.log(pc.bold('Next steps:'));
    console.log('  npm install');
    console.log('  npm run build');
  } catch (error) {
    const message = error instanceof Error ? error.message : 'Unknown error occurred';
    console.error(pc.red(`Error: ${message}`));
    process.exit(1);
  }
}

/**
 * Run in interactive mode with @clack/prompts
 */
async function runInteractive(): Promise<void> {
  console.log();
  p.intro(pc.bgCyan(pc.black(' create-artx ')));

  const projectName = await getProjectNamePrompt();
  if (p.isCancel(projectName)) {
    p.cancel('Operation cancelled.');
    process.exit(0);
  }

  const template = await getTemplatePrompt();
  if (p.isCancel(template)) {
    p.cancel('Operation cancelled.');
    process.exit(0);
  }

  const tokenPrefix = await getTokenPrefixPrompt();
  if (p.isCancel(tokenPrefix)) {
    p.cancel('Operation cancelled.');
    process.exit(0);
  }

  const options: ProjectOptions = {
    projectName,
    template: template as TemplateType,
    tokenPrefix,
  };

  const spinner = p.spinner();
  spinner.start('Creating your Artx project...');

  try {
    await scaffoldProject(options);
    spinner.stop('Project created!');

    const nextSteps = [`cd ${projectName}`, 'npm install', 'npm run build'];

    p.note(nextSteps.join('\n'), 'Next steps');

    p.outro(pc.green('✨ Happy designing!'));
  } catch (error) {
    spinner.stop('Failed to create project');

    const message = error instanceof Error ? error.message : 'Unknown error occurred';
    p.log.error(pc.red(message));
    process.exit(1);
  }
}

async function main(): Promise<void> {
  const args = parseCliArgs();

  // Handle help and version flags
  if (args.help) {
    showHelp();
    process.exit(0);
  }

  if (args.version) {
    showVersion();
    process.exit(0);
  }

  // Check if all required arguments are provided for non-interactive mode
  const template = args.noTemplate ? 'none' : args.template;
  const hasAllArgs = template && args.prefix;

  if (hasAllArgs) {
    // Run in non-interactive mode
    await runNonInteractive(template as TemplateType, args.prefix!);
  } else if (isTTY()) {
    // Fall back to interactive mode if we have a TTY
    await runInteractive();
  } else {
    // No TTY and missing arguments - show error and help
    console.error(pc.red('Error: Missing required arguments for non-interactive mode.'));
    console.error();
    console.error(
      'When running in a non-interactive environment (CI, pipes, etc.), ' +
        'all arguments must be provided via command line.',
    );
    showHelp();
    process.exit(1);
  }
}

main().catch((error: unknown) => {
  console.error('Unexpected error:', error);
  process.exit(1);
});

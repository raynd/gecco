#!/usr/bin/env node

import { parseArgs } from 'node:util';
import * as p from '@clack/prompts';
import pc from 'picocolors';
import {
  type ProjectOptions,
  type TemplateType,
  VALID_TEMPLATES,
  getProjectNamePrompt,
  getTemplatePrompt,
  getTokenPrefixPrompt,
  validateProjectName,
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
    description: 'Template to use (default, minimal)',
  },
  prefix: {
    type: 'string' as const,
    short: 'p',
    description: 'CSS custom property prefix',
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
${pc.bold('Usage:')} artx-create [project-name] [options]

${pc.bold('Arguments:')}
  project-name          Name of the project to create

${pc.bold('Options:')}
  -t, --template <type>  Template to use (${VALID_TEMPLATES.join(', ')}) [default: "default"]
  -p, --prefix <prefix>  CSS custom property prefix [default: "ds"]
  -h, --help             Show this help message
  -v, --version          Show version number

${pc.bold('Examples:')}
  ${pc.dim('# Interactive mode')}
  $ pnpm dlx @raynd/artx-create

  ${pc.dim('# Non-interactive mode with all arguments')}
  $ pnpm dlx @raynd/artx-create my-project --template default --prefix ds
  $ pnpm dlx @raynd/artx-create my-project -t minimal -p acme
`);
}

/**
 * Display version
 */
function showVersion(): void {
  // Version is managed in package.json
  console.log('0.1.7');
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
  projectName?: string;
  template?: string;
  prefix?: string;
  help: boolean;
  version: boolean;
}

function parseCliArgs(): ParsedArgs {
  try {
    const { values, positionals } = parseArgs({
      options: CLI_OPTIONS,
      allowPositionals: true,
      strict: true,
    });

    return {
      projectName: positionals[0],
      template: values.template,
      prefix: values.prefix,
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
async function runNonInteractive(
  projectName: string,
  template: string,
  prefix: string,
): Promise<void> {
  // Validate all arguments
  const projectNameError = validateProjectName(projectName);
  if (projectNameError) {
    console.error(pc.red(`Error: ${projectNameError}`));
    process.exit(1);
  }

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
    projectName,
    template,
    tokenPrefix: prefix,
  };

  console.log(pc.cyan(`Creating Artx project "${projectName}"...`));

  try {
    await scaffoldProject(options);
    console.log(pc.green(`✓ Project "${projectName}" created successfully!`));
    console.log();
    console.log(pc.bold('Next steps:'));
    console.log(`  cd ${projectName}`);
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
    template,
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
  const hasAllArgs = args.projectName && args.template && args.prefix;

  if (hasAllArgs) {
    // Run in non-interactive mode
    await runNonInteractive(args.projectName!, args.template!, args.prefix!);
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

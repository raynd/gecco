#!/usr/bin/env node

import * as p from '@clack/prompts';
import pc from 'picocolors';
import {
  type ProjectOptions,
  getProjectNamePrompt,
  getTemplatePrompt,
  getTokenPrefixPrompt,
} from './prompts.js';
import { scaffoldProject } from './scaffold.js';

async function main(): Promise<void> {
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

main().catch((error: unknown) => {
  console.error('Unexpected error:', error);
  process.exit(1);
});

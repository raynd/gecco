import { mkdir, readdir, readFile, stat, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { dirname, join } from 'node:path';
import type { ProjectOptions } from './prompts.js';
import { getTemplateFiles, processTemplate } from './templates.js';

/**
 * Creates a directory and all parent directories if they don't exist
 */
async function ensureDir(dirPath: string): Promise<void> {
  await mkdir(dirPath, { recursive: true });
}

/**
 * Writes a file, creating parent directories as needed
 */
async function writeFileWithDir(filePath: string, content: string): Promise<void> {
  await ensureDir(dirname(filePath));
  await writeFile(filePath, content, 'utf-8');
}

/**
 * Context object passed to handlebars templates
 */
interface TemplateContext {
  projectName: string;
  tokenPrefix: string;
  template: string;
  [key: string]: string;
}

/**
 * Searches for an existing .npmrc file containing @raynd scope configuration
 * Looks in: current directory, parent directories, and ~/.npmrc
 */
async function findNpmrc(): Promise<string | null> {
  // Search upward from current directory
  let dir = process.cwd();
  const root = dirname(dir);

  while (dir !== root) {
    const npmrcPath = join(dir, '.npmrc');
    try {
      const content = await readFile(npmrcPath, 'utf-8');
      // Check if it contains @raynd scope configuration
      if (content.includes('@raynd')) {
        return content;
      }
    } catch {
      // File doesn't exist or can't be read, continue searching
    }
    dir = dirname(dir);
  }

  // Check root directory
  try {
    const content = await readFile(join(root, '.npmrc'), 'utf-8');
    if (content.includes('@raynd')) {
      return content;
    }
  } catch {
    // Not found in root
  }

  // Finally, check global ~/.npmrc
  try {
    const globalNpmrc = join(homedir(), '.npmrc');
    const content = await readFile(globalNpmrc, 'utf-8');
    if (content.includes('@raynd')) {
      return content;
    }
  } catch {
    // Not found in global config
  }

  return null;
}

/**
 * Creates a .npmrc.example template with GitHub Packages configuration
 */
function createNpmrcExample(): string {
  return `# GitHub Packages authentication for @raynd scope
# Get a Personal Access Token (PAT) with 'read:packages' scope from:
# https://github.com/settings/tokens

@raynd:registry=https://npm.pkg.github.com
//npm.pkg.github.com/:_authToken=YOUR_GITHUB_PAT_HERE
`;
}

/**
 * Scaffolds a new Artx project based on the provided options
 *
 * If projectName is '.', scaffolds in the current directory.
 * Otherwise, scaffolds in a new subdirectory with the given project name.
 */
export async function scaffoldProject(options: ProjectOptions): Promise<void> {
  const { projectName, template, tokenPrefix } = options;
  const isCwd = projectName === '.';
  const targetDir = isCwd ? process.cwd() : join(process.cwd(), projectName);

  try {
    const stats = await stat(targetDir);
    if (stats.isDirectory()) {
      const files = await readdir(targetDir);
      if (files.length > 0) {
        if (isCwd) {
          throw new Error('Current directory is not empty. Please run in an empty directory.');
        }
        throw new Error(`Directory "${projectName}" already exists and is not empty`);
      }
    }
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
      throw error;
    }
  }

  await ensureDir(targetDir);

  const templateFiles = await getTemplateFiles(template);

  const context: TemplateContext = {
    projectName: isCwd ? projectName : projectName,
    tokenPrefix,
    template,
  };

  for (const file of templateFiles) {
    const content = processTemplate(file, context);
    const targetPath = join(targetDir, file.outputPath);
    await writeFileWithDir(targetPath, content);
  }

  // Copy or create .npmrc for GitHub Packages authentication
  const existingNpmrc = await findNpmrc();
  if (existingNpmrc) {
    // Found existing .npmrc with @raynd scope - copy it into project
    await writeFileWithDir(join(targetDir, '.npmrc'), existingNpmrc);
  } else {
    // No .npmrc found - create .npmrc.example and show warning
    const exampleContent = createNpmrcExample();
    await writeFileWithDir(join(targetDir, '.npmrc.example'), exampleContent);
    console.warn('\n⚠️  No .npmrc found with GitHub Packages authentication.');
    console.warn('📝 Created .npmrc.example - copy to .npmrc and add your GitHub PAT.');
    console.warn('🔗 Get a PAT: https://github.com/settings/tokens (read:packages scope)\n');
  }
}

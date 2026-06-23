import { mkdir, readdir, stat, writeFile } from 'node:fs/promises';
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

  // Always create .npmrc with GitHub Packages configuration
  // This enables pnpm to find @raynd/artx-cli and pre-approves build scripts
  const npmrcContent = `# GitHub Packages Configuration for @raynd scope
@raynd:registry=https://npm.pkg.github.com

# Pre-approve trusted packages for build scripts
enable-pre-post-scripts=true
`;
  await writeFileWithDir(join(targetDir, '.npmrc'), npmrcContent);
}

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
 */
export async function scaffoldProject(options: ProjectOptions): Promise<void> {
  const { projectName, template, tokenPrefix } = options;
  const targetDir = join(process.cwd(), projectName);

  // Check if target directory already exists
  try {
    const stats = await stat(targetDir);
    if (stats.isDirectory()) {
      const files = await readdir(targetDir);
      if (files.length > 0) {
        throw new Error(`Directory "${projectName}" already exists and is not empty`);
      }
    }
  } catch (error) {
    // Directory doesn't exist, which is what we want
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
      throw error;
    }
  }

  // Create project directory
  await ensureDir(targetDir);

  // Get template files
  const templateFiles = await getTemplateFiles(template);

  // Create template context
  const context: TemplateContext = {
    projectName,
    tokenPrefix,
    template,
  };

  // Process and write each template file
  for (const file of templateFiles) {
    const content = processTemplate(file, context);
    const targetPath = join(targetDir, file.outputPath);
    await writeFileWithDir(targetPath, content);
  }
}

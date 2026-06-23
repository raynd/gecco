import { mkdir, readdir, readFile, stat, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import type { ProjectOptions } from './prompts.js';
import { getTemplateFiles, processTemplate } from './templates.js';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

/**
 * Read the CLI version from this package's package.json
 */
async function getCliVersion(): Promise<string> {
  const pkgPath = join(__dirname, '..', 'package.json');
  const pkg = JSON.parse(await readFile(pkgPath, 'utf-8'));
  return pkg.version;
}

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
  const cliVersion = await getCliVersion();

  const context: TemplateContext = {
    projectName: isCwd ? projectName : projectName,
    tokenPrefix,
    template,
    cliVersion,
  };

  for (const file of templateFiles) {
    const content = processTemplate(file, context);
    const targetPath = join(targetDir, file.outputPath);
    await writeFileWithDir(targetPath, content);
  }

  // Copy .npmrc from the parent directory (where the user ran the command) if it exists,
  // otherwise generate a default one with env var token support
  const parentNpmrc = join(process.cwd(), '.npmrc');
  let npmrcContent: string;

  try {
    npmrcContent = await readFile(parentNpmrc, 'utf-8');
  } catch {
    // No parent .npmrc found — generate default with env var token
    npmrcContent = `@raynd:registry=https://npm.pkg.github.com
//npm.pkg.github.com/:_authToken=\${GITHUB_TOKEN}
`;
  }
  await writeFileWithDir(join(targetDir, '.npmrc'), npmrcContent);

  // Create pnpm-workspace.yaml with onlyBuiltDependencies (pnpm 11+ reads settings here)
  const workspaceYaml = `# Auto-approve build scripts for trusted packages
onlyBuiltDependencies:
  - "@raynd/artx-cli"
`;
  await writeFileWithDir(join(targetDir, 'pnpm-workspace.yaml'), workspaceYaml);
}

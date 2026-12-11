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
  outputPaths?: Record<string, Record<string, string>>;
  hasOutputPaths?: boolean;
  [key: string]: unknown;
}

interface PackageJsonData {
  [key: string]: unknown;
  devDependencies?: Record<string, string>;
  scripts?: Record<string, string>;
}

async function fileExists(path: string): Promise<boolean> {
  try {
    await stat(path);
    return true;
  } catch {
    return false;
  }
}

async function readJsonFile<T>(path: string): Promise<T> {
  const content = await readFile(path, 'utf-8');
  return JSON.parse(content) as T;
}

async function writeJsonFile(path: string, data: unknown): Promise<void> {
  await writeFileWithDir(path, `${JSON.stringify(data, null, 2)}\n`);
}

async function ensureWritableFile(filePath: string): Promise<void> {
  if (await fileExists(filePath)) {
    throw new Error(`File already exists: ${filePath}`);
  }
}

async function writeFileRespectingForce(
  filePath: string,
  content: string,
  force: boolean,
): Promise<void> {
  if (!force) {
    await ensureWritableFile(filePath);
  }
  await writeFileWithDir(filePath, content);
}

async function writeTemplateFiles(
  targetDir: string,
  templateFiles: Awaited<ReturnType<typeof getTemplateFiles>>,
  context: TemplateContext,
  force: boolean,
): Promise<void> {
  for (const file of templateFiles) {
    const content = processTemplate(file, context);
    const targetPath = join(targetDir, file.outputPath);
    await writeFileRespectingForce(targetPath, content, force);
  }
}

async function mergePackageJson(targetDir: string, cliVersion: string): Promise<void> {
  const packagePath = join(targetDir, 'package.json');
  if (!(await fileExists(packagePath))) {
    throw new Error('package.json not found in integration target');
  }

  const pkg = await readJsonFile<PackageJsonData>(packagePath);
  const devDependencies = { ...(pkg.devDependencies ?? {}) };
  const scripts = { ...(pkg.scripts ?? {}) };

  devDependencies['@raynd/gecco-engine'] = `^${cliVersion}`;
  if (!scripts['build:tokens']) {
    scripts['build:tokens'] = 'gecco build';
  }
  if (!scripts['validate:tokens']) {
    scripts['validate:tokens'] = 'gecco validate';
  }

  pkg.devDependencies = devDependencies;
  pkg.scripts = scripts;
  await writeJsonFile(packagePath, pkg);
}

/**
 * Scaffolds a new Gecco project based on the provided options
 *
 * If projectName is '.', scaffolds in the current directory.
 * Otherwise, scaffolds in a new subdirectory with the given project name.
 */
export async function scaffoldProject(options: ProjectOptions): Promise<void> {
  const { projectName, template, tokenPrefix, mode, outputPaths, force = false } = options;
  const isIntegrate = mode === 'integrate';
  const isCwd = projectName === '.';
  const targetDir = isIntegrate || isCwd ? process.cwd() : join(process.cwd(), projectName);

  if (isIntegrate) {
    if (!(await fileExists(join(targetDir, 'package.json')))) {
      throw new Error(
        'Integration mode requires an existing package.json in the current directory',
      );
    }
  } else {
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
  }

  const templateFiles = await getTemplateFiles(template);
  const cliVersion = await getCliVersion();

  const context: TemplateContext = {
    projectName: isCwd ? projectName : projectName,
    tokenPrefix,
    template,
    cliVersion,
    outputPaths: outputPaths && Object.keys(outputPaths).length > 0 ? outputPaths : undefined,
    hasOutputPaths: Boolean(outputPaths && Object.keys(outputPaths).length > 0),
  };

  if (isIntegrate) {
    await mergePackageJson(targetDir, cliVersion);

    const allowedOutputs = new Set([
      'gecco.config.yaml',
      '.npmrc.example',
      ...templateFiles
        .filter((file) => file.outputPath.startsWith('tokens/'))
        .map((file) => file.outputPath),
    ]);

    for (const file of templateFiles) {
      if (!allowedOutputs.has(file.outputPath) || file.outputPath === 'package.json') {
        continue;
      }
      const content = processTemplate(file, context);
      const targetPath = join(targetDir, file.outputPath);
      await writeFileRespectingForce(targetPath, content, force);
    }

    const workspacePath = join(targetDir, 'pnpm-workspace.yaml');
    if (!(await fileExists(workspacePath))) {
      const workspaceYaml = `allowBuilds:
  "@raynd/gecco-engine": true
`;
      await writeFileRespectingForce(workspacePath, workspaceYaml, force);
    }
  } else {
    await writeTemplateFiles(targetDir, templateFiles, context, force);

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
    await writeFileRespectingForce(join(targetDir, '.npmrc'), npmrcContent, force);

    // Create pnpm-workspace.yaml with allowBuilds (pnpm 11+ reads settings here)
    const workspaceYaml = `allowBuilds:
  "@raynd/gecco-engine": true
`;
    await writeFileRespectingForce(join(targetDir, 'pnpm-workspace.yaml'), workspaceYaml, force);
  }
}

import { readdir, stat } from 'node:fs/promises';
import { join } from 'node:path';

export type FrameworkType = 'nextjs' | 'nuxt' | 'storybook' | 'vite' | 'generic';
export type PackageManager = 'npm' | 'pnpm' | 'yarn' | 'bun' | null;
export type ProjectMode = 'standalone' | 'integrate';

export interface ProjectDetection {
  hasPackageJson: boolean;
  packageManager: PackageManager;
  framework: FrameworkType;
  suggestedMode: ProjectMode;
}

export type OutputPaths = Partial<Record<'css' | 'scss' | 'js' | 'json', string>>;

const OUTPUT_PATH_SUGGESTIONS: Record<FrameworkType, OutputPaths> = {
  nextjs: {
    css: './src/styles/tokens.css',
    scss: './src/styles/tokens.scss',
    js: './src/lib/tokens.mjs',
    json: './src/tokens/tokens.json',
  },
  nuxt: {
    css: './assets/tokens.css',
    scss: './assets/tokens.scss',
    js: './utils/tokens.mjs',
    json: './assets/tokens.json',
  },
  storybook: {
    css: './src/tokens/tokens.css',
    json: './src/tokens/tokens.json',
  },
  vite: {
    css: './src/tokens.css',
    scss: './src/tokens.scss',
    js: './src/tokens.mjs',
    json: './src/tokens.json',
  },
  generic: {
    css: './build/tokens.css',
    scss: './build/tokens.scss',
    js: './build/tokens.mjs',
    json: './build/tokens.json',
  },
};

async function pathExists(path: string): Promise<boolean> {
  try {
    await stat(path);
    return true;
  } catch {
    return false;
  }
}

async function hasAnyFile(cwd: string, names: string[]): Promise<boolean> {
  const entries = await readdir(cwd);
  return names.some((name) => entries.includes(name));
}

export async function detectProject(cwd: string): Promise<ProjectDetection> {
  const entries = await readdir(cwd);
  const hasPackageJson = entries.includes('package.json');

  let packageManager: PackageManager = null;
  if (entries.includes('pnpm-lock.yaml')) packageManager = 'pnpm';
  else if (entries.includes('yarn.lock')) packageManager = 'yarn';
  else if (entries.includes('bun.lockb')) packageManager = 'bun';
  else if (entries.includes('package-lock.json')) packageManager = 'npm';

  let framework: FrameworkType = 'generic';
  if (await hasAnyFile(cwd, ['next.config.js', 'next.config.mjs', 'next.config.ts'])) {
    framework = 'nextjs';
  } else if (await hasAnyFile(cwd, ['nuxt.config.js', 'nuxt.config.mjs', 'nuxt.config.ts'])) {
    framework = 'nuxt';
  } else if (await pathExists(join(cwd, '.storybook'))) {
    framework = 'storybook';
  } else if (await hasAnyFile(cwd, ['vite.config.js', 'vite.config.mjs', 'vite.config.ts'])) {
    framework = 'vite';
  }

  return {
    hasPackageJson,
    packageManager,
    framework,
    suggestedMode: hasPackageJson ? 'integrate' : 'standalone',
  };
}

export function suggestOutputPaths(framework: FrameworkType, domainName: string): OutputPaths {
  const base = OUTPUT_PATH_SUGGESTIONS[framework];
  return {
    css: base.css?.replace(/tokens\.css$/, `${domainName}.tokens.css`),
    scss: base.scss?.replace(/tokens\.scss$/, `${domainName}.tokens.scss`),
    js: base.js?.replace(/tokens\.mjs$/, `${domainName}.tokens.mjs`),
    json: base.json?.replace(/tokens\.json$/, `${domainName}.tokens.json`),
  };
}

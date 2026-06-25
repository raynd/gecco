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

// The hook runs lint-staged against the whole worktree. Run each package's
// Biome from its own directory, and use the explicit workspace config elsewhere.
import path from 'node:path';

// Every directory with its own biome.json, longest-first so a more
// specific nested root would win if one is ever added (none currently
// nest).
const PACKAGE_ROOTS = [
  'nodejs/apps/components-sandbox',
  'nodejs/apps/docs-consumer',
  'nodejs/apps/docs-developer',
  'examples/storybook-dtcg',
  'examples/storybook-figma',
  'examples/storybook-modular-scale',
  'nodejs/packages/gecco-create',
  'nodejs/packages/gecco-storybook-addons',
].sort((a, b) => b.length - a.length);

function packageRootFor(absoluteFile) {
  const rel = path
    .relative(path.resolve(import.meta.dirname, '..'), absoluteFile)
    .split(path.sep)
    .join('/');
  return PACKAGE_ROOTS.find((root) => rel === root || rel.startsWith(`${root}/`));
}

function biomeCheckCommand(files) {
  const groups = new Map(); // package root ('' = repo root itself) -> files
  for (const file of files) {
    const root = packageRootFor(file) ?? '';
    if (!groups.has(root)) groups.set(root, []);
    groups.get(root).push(file);
  }

  return [...groups.entries()].map(([root, groupFiles]) => {
    const quotedFiles = groupFiles.map((f) => JSON.stringify(f)).join(' ');
    const check = `pnpm --dir ${root || 'nodejs'} exec biome check`;
    // --write applies safe fixes (lint-staged re-stages the result);
    // --error-on-warnings keeps warning-level rules (e.g. noExplicitAny)
    // commit-blocking, matching the strictness of the previous
    // `biome check . --error-on-warnings` pre-commit step;
    // --no-errors-on-unmatched because Biome has no Markdown
    // linter/formatter enabled, so *.md matches here are always
    // "unmatched" and must not fail the commit.
    return `${check} --write --error-on-warnings --no-errors-on-unmatched ${quotedFiles}`;
  });
}

export default {
  '*.{js,mjs,cjs,ts,mts,cts,tsx,jsx,json,jsonc,astro,css,scss,md,mdx}': biomeCheckCommand,
};

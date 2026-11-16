// lint-staged config (repo root).
//
// Biome resolves its config purely from the *current working directory* —
// it does not walk up from a target file's own location when invoked from
// elsewhere (verified empirically: `biome check <path-inside-docs-consumer>`
// run from the repo root uses the root `biome.json`, which explicitly
// excludes docs-consumer/docs-developer/examples/*/gecco-create/
// gecco-storybook-addons, and silently skips those files).
//
// Each of those packages has its own `biome.json` (`extends:
// ["../biome.base.json"]` or `["../../biome.base.json"]`), which is only
// picked up when Biome's CWD is set *inside* that package. So staged files
// are grouped by which package root they fall under, and each group is
// checked via `pnpm --dir <root> exec biome check` from that root — the
// same routing `pnpm lint`'s `lint:packages`/`lint:examples` scripts use,
// just scoped to staged files instead of the whole package.
import path from 'node:path';

// Every directory with its own biome.json, longest-first so a more
// specific nested root would win if one is ever added (none currently
// nest).
const PACKAGE_ROOTS = [
  'docs-consumer',
  'docs-developer',
  'examples/storybook-dtcg',
  'examples/storybook-figma',
  'examples/storybook-modular-scale',
  'packages/gecco-create',
  'packages/gecco-storybook-addons',
].sort((a, b) => b.length - a.length);

function packageRootFor(absoluteFile) {
  const rel = path.relative(process.cwd(), absoluteFile);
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
    const prefix = root ? `pnpm --dir ${root} exec ` : '';
    // --write applies safe fixes (lint-staged re-stages the result);
    // --error-on-warnings keeps warning-level rules (e.g. noExplicitAny)
    // commit-blocking, matching the strictness of the previous
    // `biome check . --error-on-warnings` pre-commit step;
    // --no-errors-on-unmatched because Biome has no Markdown
    // linter/formatter enabled, so *.md matches here are always
    // "unmatched" and must not fail the commit.
    return `${prefix}biome check --write --error-on-warnings --no-errors-on-unmatched ${quotedFiles}`;
  });
}

export default {
  '*.{js,mjs,cjs,ts,mts,cts,tsx,jsx,json,jsonc,astro,css,scss,md,mdx}': biomeCheckCommand,
};

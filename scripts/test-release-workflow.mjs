import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { test } from 'node:test';

const workflow = readFileSync(new URL('../.github/workflows/release.yml', import.meta.url), 'utf8');
const match = workflow.match(/ {8}run: &publish_package \|\n((?: {10}.*\n|\n)+)/);
assert.ok(match, 'Missing shared publish step');
const publish = match[1].replace(/^ {10}/gm, '');

test('Storybook jobs generate manifests before typechecking', () => {
  const ci = readFileSync(new URL('../.github/workflows/ci.yml', import.meta.url), 'utf8');
  for (const name of [
    'build-storybook',
    'build-storybook-figma',
    'build-storybook-modular-scale',
  ]) {
    const job = ci
      .split(/\n(?= {2}[a-z][\w-]*:\n)/)
      .find((section) => section.startsWith(`  ${name}:\n`));
    assert.ok(job, `Missing ${name} job`);
    const build = job.indexOf('run: ../../packages/gecco-engine/target/release/gecco build');
    const typecheck = job.indexOf('run: pnpm typecheck');
    assert.ok(build >= 0 && typecheck > build, `${name} must build manifests first`);
  }
});

test('all three publish jobs use the shared step', () => {
  assert.equal((workflow.match(/run: \*publish_package/g) || []).length, 2);
  for (const owner of [
    'packages/gecco-engine',
    'packages/gecco-create',
    'integrations/storybook',
  ]) {
    assert.ok(workflow.includes(`working-directory: ${owner}\n        shell: bash`), owner);
  }
});

for (const [mode, expectedStatus, expectedMessage] of [
  ['success', 0, 'published'],
  ['duplicate', 0, 'already published; skipping'],
  ['auth-error', 1, 'Failed to publish'],
  ['duplicate-view-error', 1, 'Failed to publish'],
  ['duplicate-wrong-version', 1, 'Failed to publish'],
]) {
  test(`publish: ${mode}`, () => {
    const dir = mkdtempSync(path.join(os.tmpdir(), 'release-test-'));
    try {
      writeFileSync(
        path.join(dir, 'package.json'),
        '{"name":"@raynd/gecco-engine","version":"1.3.0"}',
      );
      const npm = path.join(dir, 'npm');
      writeFileSync(
        npm,
        `#!/bin/sh
if [ "$1" = publish ]; then
  case "$MODE" in
    success) echo published; exit 0 ;;
    auth-error) echo "npm error authentication failed" >&2; exit 1 ;;
    *) echo "npm error You cannot publish over the previously published versions: 1.3.0." >&2; exit 1 ;;
  esac
fi
if [ "$1" = view ]; then
  case "$MODE" in
    duplicate) echo 1.3.0; exit 0 ;;
    duplicate-wrong-version) echo 1.2.0; exit 0 ;;
    *) echo "npm error registry unavailable" >&2; exit 1 ;;
  esac
fi
exit 2
`,
      );
      chmodSync(npm, 0o755);
      const result = spawnSync('bash', ['-eo', 'pipefail', '-c', publish], {
        cwd: dir,
        env: { ...process.env, PATH: `${dir}:${process.env.PATH}`, MODE: mode },
        encoding: 'utf8',
      });
      assert.equal(result.status, expectedStatus, result.stdout + result.stderr);
      assert.match(result.stdout + result.stderr, new RegExp(expectedMessage));
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
}

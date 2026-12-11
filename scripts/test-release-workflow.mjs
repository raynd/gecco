import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import {
  chmodSync,
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { test } from 'node:test';

const workflow = readFileSync(new URL('../.github/workflows/release.yml', import.meta.url), 'utf8');
const match = workflow.match(/ {8}run: &publish_package \|\n((?: {10}.*\n|\n)+)/);
assert.ok(match, 'Missing shared publish step');
const publish = match[1].replace(/^ {10}/gm, '');

test('release driver bumps the three relocated distributions and native CLI together', (t) => {
  const dir = mkdtempSync(path.join(os.tmpdir(), 'release-driver-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const distributions = ['gecco-engine', 'gecco-create', 'gecco-storybook-addons'];
  const manifests = [
    'nodejs/package.json',
    ...distributions.map((name) => `nodejs/packages/${name}/package.json`),
  ];
  const cli = 'rust/apps/gecco-cli/Cargo.toml';
  for (const file of [...manifests, cli, 'scripts/release.mjs']) {
    mkdirSync(path.dirname(path.join(dir, file)), { recursive: true });
    copyFileSync(new URL(`../${file}`, import.meta.url), path.join(dir, file));
  }
  const bin = path.join(dir, 'bin');
  mkdirSync(bin);
  const fake = (name, body) =>
    writeFileSync(path.join(bin, name), `#!/bin/sh\n${body}\n`, { mode: 0o755 });
  fake('pnpm', 'exit 0');
  fake('cargo', 'test "$*" = "check --manifest-path rust/Cargo.toml -p gecco-cli"');
  fake(
    'git',
    `case "$1" in
    branch) echo main ;;
    rev-list) PATH="$SYSTEM_PATH" exec git -C "$SOURCE" rev-list "$2" "$3" HEAD...HEAD ;;
    add) printf '%s\\n' "$@" > staged ;;
    status|fetch|commit|tag|push) exit 0 ;;
    *) exit 1 ;;
  esac`,
  );
  const result = spawnSync(process.execPath, ['scripts/release.mjs', '9.8.7', '--notes', 'test'], {
    cwd: dir,
    env: {
      ...process.env,
      PATH: `${bin}:${process.env.PATH}`,
      SYSTEM_PATH: process.env.PATH,
      SOURCE: path.resolve(import.meta.dirname, '..'),
    },
    input: 'yes\n',
    encoding: 'utf8',
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  for (const file of manifests) {
    assert.equal(JSON.parse(readFileSync(path.join(dir, file))).version, '9.8.7');
  }
  assert.match(readFileSync(path.join(dir, cli), 'utf8'), /^version = "9\.8\.7"$/m);
  assert.deepEqual(readFileSync(path.join(dir, 'staged'), 'utf8').trim().split('\n'), [
    'add',
    '--',
    ...manifests,
    cli,
    'rust/Cargo.lock',
  ]);
});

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
    const build = job.indexOf('run: ../../rust/target/release/gecco build');
    const typecheck = job.indexOf('run: pnpm typecheck');
    assert.ok(build >= 0 && typecheck > build, `${name} must build manifests first`);
  }
});

test('all three publish jobs use the shared step', () => {
  assert.equal((workflow.match(/run: \*publish_package/g) || []).length, 2);
  assert.equal(
    workflow.split(/working-directory: \$\{\{ steps\.owner\.outputs\.path \}\}\n {8}shell: bash/)
      .length - 1,
    3,
  );
});

test('release selects the package manager and addon from the checked-out tag', (t) => {
  const detect = workflow.match(/id: tag-pnpm\n +run: \|\n((?: {10}.+\n)+)/)?.[1];
  assert.ok(detect);
  const command = workflow.match(
    /id: owner\n +working-directory: \$\{\{ steps\.tag-pnpm\.outputs\.workspace \}\}\n +run: (.+)/,
  )?.[1];
  assert.ok(command);
  const { packageManager } = JSON.parse(
    readFileSync(new URL('../nodejs/package.json', import.meta.url)),
  );
  for (const [workspace, owner, pin] of [
    ['.', 'integrations/storybook', undefined],
    ['.', 'typescript/packages/gecco-storybook-addons', packageManager],
    ['nodejs', 'packages/gecco-storybook-addons', packageManager],
  ]) {
    const root = mkdtempSync(path.join(os.tmpdir(), 'release-layout-'));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    const cwd = path.join(root, workspace);
    mkdirSync(path.join(cwd, owner), { recursive: true });
    writeFileSync(
      path.join(cwd, 'package.json'),
      JSON.stringify({ private: true, packageManager: pin }),
    );
    writeFileSync(path.join(cwd, 'pnpm-workspace.yaml'), `packages:\n  - ${owner}\n`);
    writeFileSync(
      path.join(cwd, owner, 'package.json'),
      '{"name":"@raynd/gecco-storybook-addons","version":"1.0.0"}',
    );
    const output = path.join(root, 'step-output');
    const discovery = spawnSync('bash', ['-ec', detect], {
      cwd: root,
      env: { ...process.env, GITHUB_OUTPUT: output },
      encoding: 'utf8',
    });
    assert.equal(discovery.status, 0, discovery.stderr);
    assert.equal(
      readFileSync(output, 'utf8'),
      `workspace=${workspace}\n${pin ? '' : 'version=10.34.4\n'}`,
    );
    writeFileSync(output, '');
    const result = spawnSync('bash', ['-ec', command], {
      cwd,
      env: {
        ...process.env,
        GITHUB_OUTPUT: output,
        PUBLISH_PACKAGE: '@raynd/gecco-storybook-addons',
      },
      encoding: 'utf8',
    });
    assert.equal(result.status, 0, result.stderr);
    assert.equal(
      readFileSync(output, 'utf8').trim(),
      `path=${realpathSync(path.join(cwd, owner))}`,
    );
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

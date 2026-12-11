import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';

const root = path.resolve(import.meta.dirname, '..');
const binary = path.join(
  root,
  'rust/target/release',
  process.platform === 'win32' ? 'gecco.exe' : 'gecco',
);
const addon = path.join(root, 'nodejs/packages/gecco-storybook-addons');
const source = path.join(root, 'rust/engines/design-token-engine/examples/component-tokens');
const spec = path.join(root, 'rust/engines/ui-component-generator/examples/button/button.json');

test('one catalog renders three Button targets and the TSX satisfies React’s event types', (t) => {
  // Compile as a consumer with the addon's installed React runtime and declarations.
  const cwd = mkdtempSync(path.join(addon, '.artifact-test-'));
  t.after(() => rmSync(cwd, { force: true, recursive: true }));
  for (const name of ['button.tokens.json', 'gecco.config.yaml']) {
    copyFileSync(path.join(source, name), path.join(cwd, name));
  }
  execFileSync(binary, ['build', 'components', '--format', 'catalog'], { cwd });
  let sharedCss;
  for (const [target, extension] of [
    ['react', 'tsx'],
    ['handlebars', 'hbs'],
    ['native-html', 'html'],
  ]) {
    execFileSync(
      binary,
      [
        'component',
        spec,
        '--token-catalog',
        'build/catalog/components.token-catalog.json',
        '--target',
        target,
        '--output',
        target,
      ],
      { cwd },
    );
    assert.match(readFileSync(path.join(cwd, target, `button.${extension}`), 'utf8'), /<button\b/);
    const css = readFileSync(path.join(cwd, target, 'button.css'), 'utf8');
    assert.match(css, /#0069d9/);
    if (sharedCss !== undefined) assert.equal(css, sharedCss);
    sharedCss = css;
  }
  execFileSync(
    process.execPath,
    [
      path.join(root, 'nodejs/node_modules/typescript/bin/tsc'),
      '--noEmit',
      '--strict',
      '--skipLibCheck',
      '--jsx',
      'react-jsx',
      '--moduleResolution',
      'bundler',
      '--module',
      'esnext',
      '--target',
      'es2022',
      'react/button.tsx',
    ],
    { cwd, stdio: 'inherit' },
  );
});

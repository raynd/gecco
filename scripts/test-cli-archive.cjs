const assert = require('node:assert/strict');
const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const test = require('node:test');
const { installArchive } = require('../nodejs/packages/gecco-engine/scripts/postinstall.js');

test('install only the platform binary and preserve it if the next archive is incomplete', async (t) => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'gecco archive-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const bin = path.join(root, 'bin');
  fs.mkdirSync(bin);
  const windows = process.platform === 'win32';
  const name = windows ? 'gecco.exe' : 'gecco';
  const target = path.join(bin, name);
  const archive = path.join(root, windows ? 'release.zip' : 'release.tar.gz');
  fs.writeFileSync(path.join(root, name), 'compiled CLI');
  fs.writeFileSync(path.join(root, 'README'), 'release notes');
  for (const complete of [true, false]) {
    const files = complete ? [name, 'README'] : ['README'];
    // Windows ships bsdtar; -a selects zip from the filename.
    execFileSync('tar', [windows ? '-acf' : '-czf', archive, ...files], { cwd: root });
    const result = installArchive(fs.createReadStream(archive), target);
    if (complete) await result;
    else await assert.rejects(result);
    assert.deepEqual(fs.readdirSync(bin), [name]);
    assert.equal(fs.readFileSync(target, 'utf8'), 'compiled CLI');
  }
});

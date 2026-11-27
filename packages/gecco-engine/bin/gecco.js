#!/usr/bin/env node

const { execFileSync } = require('node:child_process');
const path = require('node:path');
const os = require('node:os');
const fs = require('node:fs');

const ext = os.platform() === 'win32' ? '.exe' : '';
const binPath = path.join(__dirname, `gecco-bin${ext}`);

if (!fs.existsSync(binPath)) {
  console.error(
    '❌ gecco binary not found.\n\n' +
      '   The postinstall script may not have run.\n' +
      '   Try: cd node_modules/@raynd/gecco-engine && node scripts/postinstall.js\n',
  );
  process.exit(1);
}

try {
  execFileSync(binPath, process.argv.slice(2), {
    stdio: 'inherit',
    env: process.env,
  });
} catch (err) {
  process.exit(err.status || 1);
}

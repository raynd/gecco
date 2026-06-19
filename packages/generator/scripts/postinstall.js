#!/usr/bin/env node

/**
 * Postinstall script for @artx/generator
 *
 * This script runs after npm install to:
 * 1. Check if prebuilt binaries are available for this platform
 * 2. If not, attempt to build from source (requires Rust toolchain)
 */

const { execSync, spawnSync } = require('node:child_process');
const path = require('node:path');
const fs = require('node:fs');

const platform = process.platform;
const arch = process.arch;

const prebuiltDir = path.join(__dirname, '..', 'prebuilt', `${platform}-${arch}`);
const binaryName = platform === 'win32' ? 'artx.exe' : 'artx';
const prebuiltBinary = path.join(prebuiltDir, binaryName);

// Check if prebuilt binary exists
if (fs.existsSync(prebuiltBinary)) {
  console.log(`✓ Artx: Using prebuilt binary for ${platform}-${arch}`);
  process.exit(0);
}

// No prebuilt binary — try to build from source
console.log(`Artx: No prebuilt binary for ${platform}-${arch}, attempting to build from source...`);

// Check if Rust is installed
try {
  execSync('cargo --version', { stdio: 'pipe' });
} catch {
  console.error('');
  console.error('Artx requires Rust to build from source.');
  console.error('Install Rust: https://rustup.rs');
  console.error('');
  console.error('Or wait for prebuilt binaries to be available for your platform.');
  process.exit(1);
}

// Build the CLI
const generatorDir = path.join(__dirname, '..');

if (!fs.existsSync(path.join(generatorDir, 'Cargo.toml'))) {
  console.error('Cargo.toml not found — source files may be missing from this package.');
  process.exit(1);
}

console.log('Building artx (this may take a minute)...');

const result = spawnSync('cargo', ['build', '--release'], {
  cwd: generatorDir,
  stdio: 'inherit',
});

if (result.status === 0) {
  console.log('✓ Artx: Built successfully from source');
} else {
  console.error('Failed to build Artx from source.');
  process.exit(result.status ?? 1);
}

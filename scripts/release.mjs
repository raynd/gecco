#!/usr/bin/env node

/**
 * Release Script for Gecco
 *
 * Usage:
 *   pnpm release                        # Interactive release
 *   pnpm release 0.4.0                  # Release specific version
 *   pnpm release --patch                # Bump patch version
 *   pnpm release --minor                # Bump minor version
 *   pnpm release --major                # Bump major version
 *   pnpm release --patch --notes "..."  # Skip the interactive notes prompt
 *
 * The interactive release-notes prompt is terminated by typing END on its
 * own line (not Ctrl+D/Ctrl+Z — EOF handling is inconsistent across shells
 * and terminals). Prefer --notes for non-interactive/CI use.
 */

import { execSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import * as readline from 'node:readline';

const PROJECT_ROOT = path.resolve(import.meta.dirname, '..');

/**
 * Extract the value of a `--flag value` pair from argv, if present.
 */
function getFlagValue(flag) {
  const idx = process.argv.indexOf(flag);
  if (idx === -1) return undefined;
  return process.argv[idx + 1] ?? '';
}

/**
 * package.json files to update (JSON `"version": "..."` field)
 */
const PACKAGE_FILES = [
  'package.json',
  'packages/gecco-engine/package.json',
  'packages/gecco-create/package.json',
  'packages/gecco-storybook-addons/package.json',
];

/**
 * Cargo.toml files to update (TOML `version = "..."` field). Only the CLI
 * binary crate matters here: its version is compiled into the binary via
 * clap's `version` field (`gecco --version`), so it must track the npm
 * package version the binary is distributed under. The rest of the Rust
 * workspace crates are internal-only (never published to crates.io) and
 * intentionally not bumped.
 */
const CARGO_FILES = ['packages/gecco-engine/crates/cli/Cargo.toml'];

/**
 * Parse version string into [major, minor, patch]
 */
function parseVersion(versionStr) {
  const match = versionStr.match(/^(\d+)\.(\d+)\.(\d+)$/);
  if (!match) {
    throw new Error(`Invalid version format: ${versionStr}`);
  }
  return [
    Number.parseInt(match[1], 10),
    Number.parseInt(match[2], 10),
    Number.parseInt(match[3], 10),
  ];
}

/**
 * Format version array back to string
 */
function formatVersion(versionArray) {
  return versionArray.join('.');
}

/**
 * Increment version based on type
 */
function incrementVersion(currentVersion, type) {
  const [major, minor, patch] = parseVersion(currentVersion);

  switch (type) {
    case 'major':
      return formatVersion([major + 1, 0, 0]);
    case 'minor':
      return formatVersion([major, minor + 1, 0]);
    case 'patch':
      return formatVersion([major, minor, patch + 1]);
    default:
      throw new Error(`Unknown version type: ${type}`);
  }
}

/**
 * Get current version from root package.json
 */
function getCurrentVersion() {
  const pkgPath = path.join(PROJECT_ROOT, 'package.json');
  const pkg = JSON.parse(readFileSync(pkgPath, 'utf-8'));
  return pkg.version;
}

/**
 * Update version in all package.json and Cargo.toml files
 */
function updateVersions(newVersion) {
  console.log(`\n📝 Updating versions to ${newVersion}...`);

  for (const file of PACKAGE_FILES) {
    const filePath = path.join(PROJECT_ROOT, file);
    let content = readFileSync(filePath, 'utf-8');

    const oldVersionPattern = /"version":\s*"[^"]+"/;
    const newVersionLine = `"version": "${newVersion}"`;

    if (!oldVersionPattern.test(content)) {
      throw new Error(`Could not find version field in ${file}`);
    }

    content = content.replace(oldVersionPattern, newVersionLine);
    writeFileSync(filePath, content, 'utf-8');
    console.log(`  ✓ ${file}`);
  }

  for (const file of CARGO_FILES) {
    const filePath = path.join(PROJECT_ROOT, file);
    let content = readFileSync(filePath, 'utf-8');

    const oldVersionPattern = /^version = "[^"]+"/m;
    const newVersionLine = `version = "${newVersion}"`;

    if (!oldVersionPattern.test(content)) {
      throw new Error(`Could not find version field in ${file}`);
    }

    content = content.replace(oldVersionPattern, newVersionLine);
    writeFileSync(filePath, content, 'utf-8');
    console.log(`  ✓ ${file}`);
  }
}

/**
 * Prompt user for input
 */
function prompt(question) {
  const rl = readline.createInterface({
    input: process.stdin,
    output: process.stdout,
  });

  return new Promise((resolve) => {
    rl.question(question, (answer) => {
      rl.close();
      resolve(answer);
    });
  });
}

/**
 * Execute shell command
 */
function exec(cmd, options = {}) {
  try {
    return execSync(cmd, {
      cwd: PROJECT_ROOT,
      stdio: 'pipe',
      ...options,
    }).toString();
  } catch (error) {
    console.error(`Command failed: ${cmd}`);
    console.error(error.message);
    process.exit(1);
  }
}

/**
 * Main release flow
 */
async function release() {
  try {
    console.log('\n🚀 Gecco Release Script (GitHub Flow)\n');

    // Check branch
    const currentBranch = exec('git branch --show-current').trim();
    if (currentBranch !== 'main') {
      console.error(`❌ Error: Releases must be created from 'main' branch`);
      console.error(`Currently on: ${currentBranch}\n`);
      console.error('GitHub Flow workflow:');
      console.error('  1. Work on feature/* or fix/* branches');
      console.error('  2. Create PR to merge into main');
      console.error('  3. Switch to main: git checkout main');
      console.error('  4. Pull latest: git pull origin main');
      console.error('  5. Run release: pnpm release\n');
      process.exit(1);
    }

    // Check for uncommitted changes
    const status = exec('git status --porcelain').trim();
    if (status) {
      console.error('❌ Error: Uncommitted changes detected');
      console.error('Please commit all changes before releasing:\n');
      console.error(status);
      process.exit(1);
    }

    // Check that main is up to date with remote
    exec('git fetch origin');
    const behind = exec('git rev-list --left-only --count origin/main...HEAD').trim();
    if (behind !== '0') {
      console.error('❌ Error: main branch is behind origin/main');
      console.error('Please pull latest: git pull origin main\n');
      process.exit(1);
    }

    // Run formatter
    console.log('💅 Running formatter...');
    try {
      exec('pnpm format');
      console.log('  ✓ Formatting applied\n');
    } catch (_error) {
      console.error('❌ Formatter failed. Please fix issues and try again.');
      process.exit(1);
    }

    // Run linter
    console.log('🔍 Running linter...');
    try {
      exec('pnpm lint');
      console.log('  ✓ Linter passed\n');
    } catch (_error) {
      console.error('❌ Linter failed. Please fix issues and try again.');
      process.exit(1);
    }

    // Run tests
    console.log('🧪 Running tests...');
    try {
      exec('pnpm test');
      console.log('  ✓ Tests passed\n');
    } catch (_error) {
      console.error('❌ Tests failed. Please fix issues and try again.');
      process.exit(1);
    }

    // Determine version
    const currentVersion = getCurrentVersion();
    let newVersion;

    // Check command line arguments (order-independent — --notes may appear
    // anywhere alongside a bump flag or explicit version).
    const arg = process.argv
      .slice(2)
      .find((a) => ['--major', '--minor', '--patch'].includes(a) || /^\d+\.\d+\.\d+$/.test(a));

    if (arg && ['--major', '--minor', '--patch'].includes(arg)) {
      const type = arg.replace('--', '');
      newVersion = incrementVersion(currentVersion, type);
      console.log(`Current version: ${currentVersion}`);
      console.log(`New version: ${newVersion} (${type})`);
    } else if (arg && /^\d+\.\d+\.\d+$/.test(arg)) {
      newVersion = arg;
      console.log(`Current version: ${currentVersion}`);
      console.log(`New version: ${newVersion}`);
    } else {
      // Interactive mode
      console.log(`Current version: ${currentVersion}\n`);
      console.log('How do you want to bump the version?');
      console.log('  1. Patch (0.3.1) - bug fixes');
      console.log('  2. Minor (0.4.0) - new features');
      console.log('  3. Major (1.0.0) - breaking changes');
      console.log('  4. Custom version\n');

      const choice = await prompt('Enter your choice (1-4): ');

      if (choice === '1') {
        newVersion = incrementVersion(currentVersion, 'patch');
      } else if (choice === '2') {
        newVersion = incrementVersion(currentVersion, 'minor');
      } else if (choice === '3') {
        newVersion = incrementVersion(currentVersion, 'major');
      } else if (choice === '4') {
        newVersion = await prompt('Enter new version (e.g., 0.4.0): ');
      } else {
        console.error('Invalid choice');
        process.exit(1);
      }
    }

    // Validate new version
    try {
      parseVersion(newVersion);
    } catch (error) {
      console.error(`❌ ${error.message}`);
      process.exit(1);
    }

    // Get release notes. Prefer a --notes flag (works non-interactively and
    // avoids terminal-specific EOF handling entirely); fall back to an
    // interactive multi-line prompt terminated by a sentinel line, since
    // Ctrl+D/Ctrl+Z EOF behavior is inconsistent across shells/terminals.
    let releaseNotes = getFlagValue('--notes');

    if (releaseNotes === undefined) {
      console.log('\n📋 Release Notes');
      console.log(
        'Enter release notes (multiple lines allowed). Type END on its own line to finish:\n',
      );

      const lines = [];
      const rl = readline.createInterface({
        input: process.stdin,
        output: process.stdout,
      });

      await new Promise((resolve) => {
        rl.on('line', (line) => {
          if (line.trim() === 'END') {
            rl.close();
            return;
          }
          lines.push(line);
        });
        rl.on('close', () => {
          resolve();
        });
      });

      releaseNotes = lines.join('\n');
    }

    releaseNotes = releaseNotes.trim();

    // Summary
    console.log('\n✅ Release Summary:');
    console.log(`  Version: ${newVersion}`);
    console.log(`  Tag: v${newVersion}`);
    console.log(`  Release notes:\n${releaseNotes}\n`);

    const confirm = await prompt('Proceed with release? (yes/no): ');
    if (confirm.toLowerCase() !== 'yes') {
      console.log('❌ Release cancelled');
      process.exit(0);
    }

    // Update versions
    updateVersions(newVersion);

    // Refresh Cargo.lock so the bumped crate version is reflected there too
    // (cargo build/test elsewhere never use --locked, so this isn't strictly
    // required for builds to succeed, but keeps the lockfile honest).
    console.log('\n🔄 Refreshing Cargo.lock...');
    exec('cargo check -p gecco-cli', { cwd: path.join(PROJECT_ROOT, 'packages/gecco-engine') });
    console.log('  ✓ Cargo.lock refreshed');

    // Create commit
    console.log('\n📌 Creating release commit...');
    exec(
      'git add packages/gecco-engine/package.json packages/gecco-create/package.json packages/gecco-storybook-addons/package.json package.json packages/gecco-engine/crates/cli/Cargo.toml packages/gecco-engine/Cargo.lock',
    );
    exec(`git commit -m "chore: bump version to ${newVersion}"`);
    console.log('  ✓ Commit created');

    // Create tag
    console.log('\n🏷️  Creating release tag...');
    const tagMessage = `Release v${newVersion}\n\n${releaseNotes}`;
    exec(`git tag -a v${newVersion} -m "${tagMessage.replace(/"/g, '\\"')}"`);
    console.log(`  ✓ Tag v${newVersion} created`);

    // Push
    console.log('\n📤 Pushing to remote...');
    exec('git push origin main');
    exec(`git push origin v${newVersion}`);
    console.log('  ✓ Pushed to remote');

    // Summary
    console.log('\n✨ Release Complete!\n');
    console.log(`Release v${newVersion} has been created and pushed.`);
    console.log('\nNext steps:');
    console.log('  • Continue working on main or create feature branches');
    console.log('\nAutomated CI/CD will now:');
    console.log('  1. Build binaries for all platforms');
    console.log('  2. Create GitHub Release with binaries');
    console.log('  3. Publish packages to GitHub Packages');
    console.log('\nMonitor progress at: https://github.com/raynd/gecco/actions');
    console.log(`View release: https://github.com/raynd/gecco/releases/tag/v${newVersion}\n`);
  } catch (error) {
    console.error('\n❌ Release failed:', error.message);
    process.exit(1);
  }
}

// Run
release();

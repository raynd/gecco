#!/usr/bin/env node

/**
 * Release Script for Artx
 *
 * Usage:
 *   pnpm release              # Interactive release
 *   pnpm release 0.4.0        # Release specific version
 *   pnpm release --patch      # Bump patch version
 *   pnpm release --minor      # Bump minor version
 *   pnpm release --major      # Bump major version
 */

import { execSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import * as readline from 'node:readline';

const PROJECT_ROOT = path.resolve(import.meta.dirname, '..');

/**
 * Package files to update
 */
const PACKAGE_FILES = [
  'package.json',
  'packages/artx-cli/package.json',
  'packages/artx-create/package.json',
  'packages/artx-storybook-addons/package.json',
];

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
 * Update version in all package files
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
    console.log('\n🚀 Artx Release Script (GitHub Flow)\n');

    // Check branch
    const currentBranch = exec('git rev-parse --abbrev-ref HEAD').trim();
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

    // Check command line arguments
    const arg = process.argv[2];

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

    // Get release notes
    console.log('\n📋 Release Notes');
    console.log(
      'Enter release notes (you can use multiple lines, press Ctrl+D or Ctrl+Z to finish):\n',
    );

    let releaseNotes = '';
    const rl = readline.createInterface({
      input: process.stdin,
      output: process.stdout,
    });

    await new Promise((resolve) => {
      rl.on('line', (line) => {
        releaseNotes += `${line}\n`;
      });
      rl.on('close', () => {
        resolve();
      });
    });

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

    // Create commit
    console.log('\n📌 Creating release commit...');
    exec(
      'git add packages/artx-cli/package.json packages/artx-create/package.json packages/artx-storybook-addons/package.json package.json',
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
    console.log('\nMonitor progress at: https://github.com/raynd/artx/actions');
    console.log(`View release: https://github.com/raynd/artx/releases/tag/v${newVersion}\n`);
  } catch (error) {
    console.error('\n❌ Release failed:', error.message);
    process.exit(1);
  }
}

// Run
release();

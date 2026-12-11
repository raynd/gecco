#!/usr/bin/env node

/**
 * Postinstall script for @raynd/gecco-engine
 *
 * Downloads the appropriate pre-built binary for the user's platform.
 */

const { execFileSync } = require('node:child_process');
const { pipeline } = require('node:stream/promises');
const fs = require('node:fs');
const https = require('node:https');
const path = require('node:path');
const os = require('node:os');
const tar = require('tar');

const PACKAGE_VERSION = require('../package.json').version;
const GITHUB_REPO = 'raynd/gecco';

/**
 * Find GitHub auth token from .npmrc files (project, user home)
 */
function findGithubToken() {
  // Check environment variables first
  if (process.env.GITHUB_TOKEN) return process.env.GITHUB_TOKEN;
  if (process.env.GH_TOKEN) return process.env.GH_TOKEN;

  // pnpm injects npm config as env vars during install
  const npmConfigToken = process.env['npm_config_//npm.pkg.github.com/:_authToken'];
  if (npmConfigToken) return npmConfigToken;

  const searchPaths = [];

  // Search from cwd (project root where .npmrc lives)
  let dir = process.cwd();
  for (let i = 0; i < 5; i++) {
    searchPaths.push(path.join(dir, '.npmrc'));
    const parent = path.dirname(dir);
    if (parent === dir) break;
    dir = parent;
  }

  // Walk up from the package directory (handles linked/nested installs)
  dir = path.join(__dirname, '..');
  for (let i = 0; i < 20; i++) {
    const npmrcPath = path.join(dir, '.npmrc');
    if (!searchPaths.includes(npmrcPath)) {
      searchPaths.push(npmrcPath);
    }
    const parent = path.dirname(dir);
    if (parent === dir) break;
    dir = parent;
  }

  // Also check user home
  searchPaths.push(path.join(os.homedir(), '.npmrc'));

  for (const npmrcPath of searchPaths) {
    try {
      const content = fs.readFileSync(npmrcPath, 'utf-8');
      const match = content.match(/\/\/npm\.pkg\.github\.com\/:_authToken=(.+)/);
      if (match) return match[1].trim();
    } catch {
      // File doesn't exist, try next
    }
  }

  return null;
}

/**
 * Get platform-specific binary name
 */
function getBinaryName() {
  const platform = os.platform();
  const arch = os.arch();

  const platformMap = {
    darwin: {
      x64: 'gecco-darwin-x64',
      arm64: 'gecco-darwin-arm64',
    },
    linux: {
      x64: 'gecco-linux-x64',
      arm64: 'gecco-linux-arm64',
    },
    win32: {
      x64: 'gecco-windows-x64',
    },
  };

  const platformBinaries = platformMap[platform];
  if (!platformBinaries) {
    throw new Error(`Unsupported platform: ${platform}`);
  }

  const binary = platformBinaries[arch];
  if (!binary) {
    throw new Error(`Unsupported architecture: ${arch} on ${platform}`);
  }

  return binary;
}

/**
 * Download and extract binary
 */
async function downloadBinary() {
  const binaryName = getBinaryName();
  const isWindows = os.platform() === 'win32';
  const extension = isWindows ? '.zip' : '.tar.gz';
  const assetName = `${binaryName}${extension}`;

  const binDir = path.join(__dirname, '..', 'bin');
  const targetPath = path.join(binDir, isWindows ? 'gecco-bin.exe' : 'gecco-bin');

  // Create bin directory if it doesn't exist
  if (!fs.existsSync(binDir)) {
    fs.mkdirSync(binDir, { recursive: true });
  }

  const token = findGithubToken();

  // For private repos, use the GitHub API to find and download the asset
  const releaseUrl = `https://api.github.com/repos/${GITHUB_REPO}/releases/tags/v${PACKAGE_VERSION}`;
  console.log(`Fetching release info for v${PACKAGE_VERSION}...`);

  const assetUrl = await new Promise((resolve, reject) => {
    const headers = {
      'User-Agent': 'gecco-cli',
      Accept: 'application/vnd.github+json',
    };
    if (token) headers.Authorization = `token ${token}`;

    https
      .get(releaseUrl, { headers }, (response) => {
        if (response.statusCode !== 200) {
          reject(
            new Error(
              `Failed to fetch release info (HTTP ${response.statusCode})\n\nURL: ${releaseUrl}\n\n❌ This usually means:\n  • No auth token found (private repo requires authentication)\n  • The release v${PACKAGE_VERSION} doesn't exist\n\nToken found: ${!!token}\n\n✅ Solutions:\n  1. Ensure .npmrc has: //npm.pkg.github.com/:_authToken=<YOUR_PAT>\n  2. Or set GITHUB_TOKEN environment variable\n  3. BUILD FROM SOURCE (requires Rust):\n     cd node_modules/@raynd/gecco-engine && cargo build --release\n     mv target/release/gecco bin/gecco-bin\n`,
            ),
          );
          return;
        }

        let body = '';
        response.on('data', (chunk) => {
          body += chunk;
        });
        response.on('end', () => {
          try {
            const release = JSON.parse(body);
            const asset = release.assets.find((a) => a.name === assetName);
            if (!asset) {
              reject(
                new Error(
                  `Asset "${assetName}" not found in release v${PACKAGE_VERSION}.\nAvailable: ${release.assets.map((a) => a.name).join(', ')}`,
                ),
              );
              return;
            }
            resolve(asset.url);
          } catch (e) {
            reject(new Error(`Failed to parse release info: ${e.message}`));
          }
        });
      })
      .on('error', reject);
  });

  console.log(`Downloading ${assetName}...`);

  return new Promise((resolve, reject) => {
    const headers = {
      'User-Agent': 'gecco-cli',
      Accept: 'application/octet-stream',
    };
    if (token) headers.Authorization = `token ${token}`;

    https
      .get(assetUrl, { headers }, (response) => {
        // Follow redirects (GitHub API redirects to S3 signed URL)
        if (response.statusCode === 302 || response.statusCode === 301) {
          https
            .get(
              response.headers.location,
              { headers: { 'User-Agent': 'gecco-cli' } },
              handleResponse,
            )
            .on('error', reject);
          return;
        }

        handleResponse(response);
      })
      .on('error', reject);

    async function handleResponse(response) {
      if (response.statusCode !== 200) {
        reject(
          new Error(
            `Failed to download binary (HTTP ${response.statusCode}). Check https://github.com/${GITHUB_REPO}/releases/tag/v${PACKAGE_VERSION}`,
          ),
        );
        return;
      }

      try {
        await installArchive(response, targetPath);
        console.log(`✓ Installed gecco to ${targetPath}`);
        resolve();
      } catch (err) {
        reject(err);
      }
    }
  });
}

async function installArchive(response, targetPath) {
  const isWindows = os.platform() === 'win32';
  const extractionDir = fs.mkdtempSync(path.join(path.dirname(targetPath), '.gecco-extract-'));
  try {
    const extractedPath = path.join(extractionDir, isWindows ? 'gecco.exe' : 'gecco');
    if (isWindows) {
      const archive = path.join(extractionDir, 'release.zip');
      await pipeline(response, fs.createWriteStream(archive, { flags: 'wx' }));
      execFileSync(
        'powershell.exe',
        [
          '-NoProfile',
          '-NonInteractive',
          '-Command',
          `
            $ErrorActionPreference = 'Stop'
            Add-Type -AssemblyName System.IO.Compression.FileSystem
            $zip = [IO.Compression.ZipFile]::OpenRead($env:GECCO_ARCHIVE)
            try {
              $entries = @($zip.Entries | Where-Object { $_.FullName -ceq 'gecco.exe' })
              if ($entries.Count -ne 1) { throw 'Expected one gecco.exe entry' }
              [IO.Compression.ZipFileExtensions]::ExtractToFile($entries[0], $env:GECCO_EXTRACTED)
            } finally { $zip.Dispose() }
          `,
        ],
        { env: { ...process.env, GECCO_ARCHIVE: archive, GECCO_EXTRACTED: extractedPath } },
      );
    } else {
      await tar.extract({
        input: response,
        cwd: extractionDir,
        filter: (entryPath, entry) => entryPath === 'gecco' && entry.type === 'File',
      });
    }
    if (!fs.lstatSync(extractedPath).isFile()) {
      throw new Error('Release archive did not contain a regular CLI binary');
    }
    if (!isWindows) fs.chmodSync(extractedPath, 0o755);
    fs.renameSync(extractedPath, targetPath);
  } finally {
    fs.rmSync(extractionDir, { recursive: true, force: true });
  }
}

/**
 * Check if binary already exists and works
 */
function binaryExists() {
  const isWindows = os.platform() === 'win32';
  const binPath = path.join(__dirname, '..', 'bin', isWindows ? 'gecco-bin.exe' : 'gecco-bin');

  if (!fs.existsSync(binPath)) {
    return false;
  }

  try {
    execFileSync(binPath, ['--version'], { stdio: 'pipe' });
    return true;
  } catch {
    return false;
  }
}

/**
 * Main
 */
async function main() {
  // Skip in CI or if GECCO_SKIP_POSTINSTALL is set
  if (process.env.CI || process.env.GECCO_SKIP_POSTINSTALL) {
    console.log('Skipping gecco binary download (CI or GECCO_SKIP_POSTINSTALL set)');
    return;
  }

  // Skip if running from monorepo (development)
  const isMonorepo = fs.existsSync(path.join(__dirname, '..', '..', '..', 'pnpm-workspace.yaml'));
  if (isMonorepo) {
    console.log('Skipping gecco binary download (monorepo development)');
    return;
  }

  // Skip if binary already exists
  if (binaryExists()) {
    console.log('gecco binary already installed');
    return;
  }

  try {
    await downloadBinary();
  } catch (err) {
    console.error(`\n⚠️  Failed to download gecco binary: ${err.message}`);
    console.error('\n💡 QUICK FIX: Build from source');
    console.error('════════════════════════════════════════');
    console.error('1. Install Rust: https://rust-lang.org/install');
    console.error(`2. In the Gecco source checkout at v${PACKAGE_VERSION}, run:`);
    console.error('   cargo build --locked --release -p gecco-cli');
    const ext = os.platform() === 'win32' ? '.exe' : '';
    console.error(`3. Copy packages/gecco-engine/target/release/gecco${ext} to:`);
    console.error(path.join(__dirname, '..', 'bin', `gecco-bin${ext}`));
    console.error('⚠️  The gecco command will NOT work until binary is available!\n');
    // Don't fail the install - the package can still be used
    process.exit(0);
  }
}

if (require.main === module) main();
module.exports = { installArchive };

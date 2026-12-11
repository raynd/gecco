#!/usr/bin/env node

/**
 * Postinstall script for @raynd/gecco-engine
 *
 * Downloads the appropriate pre-built binary for the user's platform.
 */

const { execSync } = require('node:child_process');
const fs = require('node:fs');
const https = require('node:https');
const path = require('node:path');
const os = require('node:os');
const zlib = require('node:zlib');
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
      x64: 'gecco-windows-x64.exe',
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
            `Failed to download binary (HTTP ${response.statusCode})\n\n✅ Solutions:\n  1. BUILD FROM SOURCE (requires Rust):\n     cd node_modules/@raynd/gecco-engine && cargo build --release\n     mv target/release/gecco bin/gecco-bin\n  2. Check: https://github.com/${GITHUB_REPO}/releases/v${PACKAGE_VERSION}\n`,
          ),
        );
        return;
      }

      try {
        if (isWindows) {
          // For Windows, we need to handle zip files
          // For simplicity, just save and extract with built-in tools
          const tempFile = path.join(os.tmpdir(), `gecco-${Date.now()}.zip`);
          const writeStream = fs.createWriteStream(tempFile);
          response.pipe(writeStream);

          writeStream.on('finish', () => {
            // Use PowerShell to extract
            execSync(
              `powershell -Command "Expand-Archive -Path '${tempFile}' -DestinationPath '${binDir}' -Force"`,
              { stdio: 'inherit' },
            );
            fs.unlinkSync(tempFile);
            // Rename extracted gecco.exe to gecco-bin.exe
            const extractedPath = path.join(binDir, 'gecco.exe');
            if (fs.existsSync(extractedPath) && extractedPath !== targetPath) {
              fs.renameSync(extractedPath, targetPath);
            }
            console.log(`✓ Installed gecco to ${targetPath}`);
            resolve();
          });
        } else {
          // Extract only the expected regular binary into an isolated directory.
          const extractionDir = fs.mkdtempSync(path.join(binDir, '.gecco-extract-'));
          const gunzip = zlib.createGunzip();
          const extract = tar.extract({
            cwd: extractionDir,
            filter: (entryPath, entry) => entryPath === 'gecco' && entry.type === 'File',
          });

          response.pipe(gunzip).pipe(extract);

          extract.on('finish', () => {
            try {
              const extractedPath = path.join(extractionDir, 'gecco');
              const extractedStat = fs.lstatSync(extractedPath);
              if (!extractedStat.isFile() || extractedStat.isSymbolicLink()) {
                throw new Error('Release archive did not contain a regular gecco binary');
              }
              fs.renameSync(extractedPath, targetPath);
              fs.chmodSync(targetPath, 0o755);
              console.log(`✓ Installed gecco to ${targetPath}`);
              resolve();
            } catch (error) {
              reject(error);
            } finally {
              fs.rmSync(extractionDir, { recursive: true, force: true });
            }
          });

          extract.on('error', (error) => {
            fs.rmSync(extractionDir, { recursive: true, force: true });
            reject(error);
          });
        }
      } catch (err) {
        reject(err);
      }
    }
  });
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
    execSync(`"${binPath}" --version`, { stdio: 'pipe' });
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
    console.error('2. Build binary:');
    console.error('   cd node_modules/@raynd/gecco-engine');
    console.error('   cargo build --release');
    console.error('   mv target/release/gecco bin/');
    console.error('   chmod +x bin/gecco  # macOS/Linux only');
    console.error('\n🔧 ALTERNATIVE: Use earlier version');
    console.error('════════════════════════════════════════');
    console.error('   npm install @raynd/gecco-engine@0.1.x\n');
    console.error('⚠️  The gecco command will NOT work until binary is available!\n');
    // Don't fail the install - the package can still be used
    process.exit(0);
  }
}

main();

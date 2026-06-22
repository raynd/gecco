#!/usr/bin/env node

/**
 * Postinstall script for @artx/cli
 *
 * Downloads the appropriate pre-built binary for the user's platform.
 */

const { execSync } = require("node:child_process");
const fs = require("node:fs");
const https = require("node:https");
const path = require("node:path");
const os = require("node:os");
const zlib = require("node:zlib");
const { pipeline } = require("node:stream/promises");
const tar = require("tar");

const PACKAGE_VERSION = require("../package.json").version;
const GITHUB_REPO = "raynd/artx";
const BINARY_NAME = "artx";

/**
 * Get platform-specific binary name
 */
function getBinaryName() {
  const platform = os.platform();
  const arch = os.arch();

  const platformMap = {
    darwin: {
      x64: "artx-darwin-x64",
      arm64: "artx-darwin-arm64",
    },
    linux: {
      x64: "artx-linux-x64",
      arm64: "artx-linux-arm64",
    },
    win32: {
      x64: "artx-windows-x64.exe",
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
  const isWindows = os.platform() === "win32";
  const extension = isWindows ? ".zip" : ".tar.gz";
  const url = `https://github.com/${GITHUB_REPO}/releases/download/v${PACKAGE_VERSION}/${binaryName}${extension}`;

  const binDir = path.join(__dirname, "..", "bin");
  const targetPath = path.join(binDir, isWindows ? "artx.exe" : "artx");

  // Create bin directory if it doesn't exist
  if (!fs.existsSync(binDir)) {
    fs.mkdirSync(binDir, { recursive: true });
  }

  console.log(`Downloading artx binary from ${url}...`);

  return new Promise((resolve, reject) => {
    https
      .get(url, { headers: { "User-Agent": "artx-cli" } }, (response) => {
        // Follow redirects
        if (response.statusCode === 302 || response.statusCode === 301) {
          https
            .get(
              response.headers.location,
              { headers: { "User-Agent": "artx-cli" } },
              handleResponse,
            )
            .on("error", reject);
          return;
        }

        handleResponse(response);
      })
      .on("error", reject);

    async function handleResponse(response) {
      if (response.statusCode !== 200) {
        reject(
          new Error(
            `Failed to download binary: HTTP ${response.statusCode}\nURL: ${url}\nThis means the release hasn't been published yet, or the version doesn't exist.\n\nTo fix this, please build the binary from source:\n1. Install Rust from https://rust-lang.org/install\n2. Run: cd node_modules/@raynd/artx-cli && cargo build --release\n3. Move the binary: mv target/release/artx bin/ (or artx.exe on Windows)\n\nOr use the artx command from the monorepo: cd /path/to/artx && pnpm cli build`,
          ),
        );
        return;
      }

      try {
        if (isWindows) {
          // For Windows, we need to handle zip files
          // For simplicity, just save and extract with built-in tools
          const tempFile = path.join(os.tmpdir(), `artx-${Date.now()}.zip`);
          const writeStream = fs.createWriteStream(tempFile);
          response.pipe(writeStream);

          writeStream.on("finish", () => {
            // Use PowerShell to extract
            execSync(
              `powershell -Command "Expand-Archive -Path '${tempFile}' -DestinationPath '${binDir}' -Force"`,
              { stdio: "inherit" },
            );
            fs.unlinkSync(tempFile);
            console.log(`✓ Installed artx to ${targetPath}`);
            resolve();
          });
        } else {
          // For Unix, extract tar.gz
          const gunzip = zlib.createGunzip();
          const extract = tar.extract({ cwd: binDir, strip: 0 });

          response.pipe(gunzip).pipe(extract);

          extract.on("finish", () => {
            // Make binary executable
            fs.chmodSync(targetPath, 0o755);
            console.log(`✓ Installed artx to ${targetPath}`);
            resolve();
          });

          extract.on("error", reject);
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
  const isWindows = os.platform() === "win32";
  const binPath = path.join(
    __dirname,
    "..",
    "bin",
    isWindows ? "artx.exe" : "artx",
  );

  if (!fs.existsSync(binPath)) {
    return false;
  }

  try {
    execSync(`"${binPath}" --version`, { stdio: "pipe" });
    return true;
  } catch {
    return false;
  }
}

/**
 * Main
 */
async function main() {
  // Skip in CI or if ARTX_SKIP_POSTINSTALL is set
  if (process.env.CI || process.env.ARTX_SKIP_POSTINSTALL) {
    console.log(
      "Skipping artx binary download (CI or ARTX_SKIP_POSTINSTALL set)",
    );
    return;
  }

  // Skip if running from monorepo (development)
  const isMonorepo = fs.existsSync(
    path.join(__dirname, "..", "..", "..", "pnpm-workspace.yaml"),
  );
  if (isMonorepo) {
    console.log("Skipping artx binary download (monorepo development)");
    return;
  }

  // Skip if binary already exists
  if (binaryExists()) {
    console.log("artx binary already installed");
    return;
  }

  try {
    await downloadBinary();
  } catch (err) {
    console.error(`\n⚠ Failed to download artx binary: ${err.message}`);
    console.error("\n💡 Quick fix: Build the binary from source");
    console.error("1. Install Rust: https://rust-lang.org/install");
    console.error(
      "2. Run: cd node_modules/@raynd/artx-cli && cargo build --release",
    );
    console.error(
      "3. Move binary: mv target/release/artx bin/ (artx.exe on Windows)",
    );
    console.error("\n🔧 Alternative: Use the monorepo");
    console.error("Run: cd /path/to/artx && pnpm cli build");
    console.error(
      "\n⚠️  The artx command will not work until the binary is available!\n",
    );
    // Don't fail the install - the package can still be used
    process.exit(0);
  }
}

main();

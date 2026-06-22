# Fix for Artx CLI Binary Issue

The issue you're experiencing is that the `artx` binary isn't available in the installed `@artx/cli` package because:

1. GitHub releases for version 0.2.0 don't include pre-built binaries
2. The postinstall script tries to download them but fails
3. The binary needs to be built from source

## Immediate Solution

You need to build the Rust binary manually. Here are the steps:

### Option 1: Build from the monorepo (recommended)

1. Clone the Artx repository:
```bash
cd ~
git clone https://github.com/raynd/artx.git
cd artx
pnpm install
pnpm build:cli
```

2. Copy the built binary to your project:
```bash
# For macOS/Linux
cp packages/artx-cli/target/release/artx ~/path/to/your/project/node_modules/@raynd/artx-cli/bin/
chmod +x ~/path/to/your/project/node_modules/@raynd/artx-cli/bin/artx

# For Windows
copy packages\artx-cli\target\release\artx.exe ~\path\to\your\project\node_modules\@raynd\artx-cli\bin\artx.exe
```

### Option 2: Use the artx command directly from the monorepo

After building the monorepo, you can run artx commands directly:
```bash
cd ~/artx
pnpm cli build
```

### Option 3: Manual installation (advanced)

If you have Rust installed, you can build the binary in your project:

1. Install Rust: https://rust-lang.org/install
2. Navigate to the cli package:
```bash
cd ~/path/to/your/project/node_modules/@raynd/artx-cli
cargo build --release
```
3. The binary will be created at: `target/release/artx` (or `.exe` on Windows)
4. Move it to the bin directory:
```bash
mv target/release/artx bin/
chmod +x bin/artx
```

## Prevention for Future Projects

To prevent this issue in new projects:

1. After creating a project with `pnpm dlx @raynd/artx-create`, run:
```bash
# First, build the monorepo
cd ~/artx
pnpm build:cli

# Then create your project and copy the binary
pnpm dlx @raynd/artx-create my-new-project
cp packages/artx-cli/target/release/artx my-new-project/node_modules/@raynd/artx-cli/bin/
```

2. Or modify the template to include build instructions in the README.
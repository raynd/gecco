# @raynd/artx-create Installation Issues - Refactor Plan

**Status**: Ready for implementation  
**Created**: 2026-06-23  
**Priority**: CRITICAL (Phase 1), HIGH (Phase 2), MEDIUM (Phase 3)

## Problem Statement

User reported two critical issues when using `pnpm dlx @raynd/artx-create my-design-system`:

1. **`.npmrc` placement issue**: The `.npmrc` file is created in the parent directory instead of inside the `my-design-system/` project folder.
2. **Post-install binary failure**: After running `npm install` in the scaffolded project, the `artx build` command fails because the binary is not found.

## Root Cause Analysis

### Issue 1: `.npmrc` Placement (CONFIRMED USER ISSUE)

**Finding**: After investigating the codebase, **`@raynd/artx-create` does NOT create or copy any `.npmrc` file**.

- Searched all source files: no `.npmrc` template exists in `templates/`
- No code references to `.npmrc` in `packages/artx-create/src/`
- The scaffolder only creates files defined in the template directories

**User's actual workflow** (confirmed 2026-06-23):
```
artx-playground/
├── .npmrc          ← exists here (for initial dlx command)
└── my-design-system/  ← created by artx-create, NO .npmrc
    ├── package.json
    └── tokens/
```

**The problem**: 
- User runs `cd my-design-system && npm install`
- npm SHOULD traverse up and find parent `.npmrc` (standard behavior)
- However, for **portability and clarity**, each project should have its own `.npmrc`
- If project is moved or cloned, the .npmrc dependency on parent directory breaks

**Best practice solution**: Copy `.npmrc` into the scaffolded project so it's self-contained.

### Issue 2: Binary Not Found (CRITICAL)

**Finding**: The `@raynd/artx-cli` package has a postinstall script (`scripts/postinstall.js`) that attempts to download pre-built binaries from GitHub Releases.

**Critical failure path**:
1. Template includes `"@raynd/artx-cli": "^0.2.0"` as a devDependency
2. User runs `npm install` in the scaffolded project
3. npm installs `@raynd/artx-cli` from GitHub Packages
4. Postinstall script runs: tries to download binary from `https://github.com/raynd/artx/releases/download/v0.2.0/artx-{platform}-{arch}.tar.gz`
5. **Download fails** because GitHub Release for v0.2.0 doesn't have attached binary artifacts
6. Postinstall exits gracefully (exit code 0) with warning message
7. The `bin/artx` symlink points to nothing
8. User runs `npm run build` → fails with "command not found"

**Why binaries are missing**:
- The v0.2.0 release was created with `git tag v0.2.0 && git push origin v0.2.0`
- No CI/CD workflow was triggered to build and upload binaries to the release
- The postinstall script expects binaries to exist at the release URL but they don't

**Existing workarounds** (documented in `.prompt/FIX_FOR_BINARY_ISSUE.md`):
- Build from source: `cd node_modules/@raynd/artx-cli && cargo build --release && mv target/release/artx bin/`
- Use monorepo: `cd ~/artx && pnpm build:cli`
- Set env var: `ARTX_SKIP_POSTINSTALL=1` (skips download but binary still won't exist)

## Proposed Solution

### Three-Phase Approach

#### Phase 1: Immediate Fix (CRITICAL)
**Goal**: Make v0.2.0 usable today by uploading missing binaries AND fixing .npmrc workflow.

**Tasks**:
1. Build binaries for all supported platforms (macOS arm64/x64, Linux x64, Windows x64)
2. Upload binaries to existing GitHub Release v0.2.0
3. **Copy .npmrc into scaffolded projects** (fixes user's reported issue)
4. Improve postinstall error messages
5. Add binary existence check wrapper
6. Test full installation flow

#### Phase 2: Automation (HIGH)
**Goal**: Prevent this issue from recurring by automating binary releases.

**Tasks**:
1. Create GitHub Actions workflow for automated binary builds
2. Test workflow with a test release
3. Document the automated release process
4. Update CONTRIBUTING.md with release guidelines

#### Phase 3: UX Polish (MEDIUM)
**Goal**: Improve documentation and user experience.

**Tasks**:
1. Update scaffolded project README with Prerequisites section
2. Add Troubleshooting section to README templates
3. (Optional) Add `--cwd` flag for in-place scaffolding

## Implementation Details

### Phase 1 Files to Modify

1. **External: GitHub Release v0.2.0**
   - Build and upload binary artifacts manually

2. **packages/artx-create/src/scaffold.ts** (NEW - .npmrc copying)
   - Add `findNpmrc()` function to search for existing .npmrc
   - Modify `scaffoldProject()` to copy .npmrc into target directory
   - If not found, create .npmrc.example and warn user
   - Lines to modify: ~34-67 (in scaffoldProject function)

3. **packages/artx-cli/scripts/postinstall.js**
   - Lines 96-100: Improve error message with actionable steps
   - Lines 199-215: Consider making error more prominent (but keep exit 0 for npm install success)

4. **packages/artx-cli/bin/artx**
   - Rewrite from shell script to Node.js wrapper
   - Add binary existence check before execution
   - Show helpful error message if binary missing

### Phase 2 Files to Create/Modify

1. **.github/workflows/release.yml** (NEW)
   - Automated workflow triggered on `v*` tags
   - Matrix strategy for cross-platform builds
   - Upload artifacts to GitHub Release

2. **docs/CONTRIBUTING.md or docs/RELEASING.md**
   - Document the automated release process
   - Explain binary publishing mechanics

### Phase 3 Files to Create/Modify

1. **templates/default/README.md.hbs**
   - Add Prerequisites section (lines 7-11)
   - Add Troubleshooting section (new section at end)

2. **templates/minimal/README.md.hbs**
   - Same updates as default

3. **packages/artx-create/src/index.ts** (OPTIONAL)
   - Add `--cwd` flag to CLI_OPTIONS
   - Handle in-place scaffolding

4. **packages/artx-create/src/scaffold.ts** (OPTIONAL)
   - Support scaffolding to current directory when `--cwd` flag is set
   - Validate directory is empty

## Testing Strategy

### Phase 1 Validation
```bash
# Clean environment
cd /tmp

# Test full installation flow
pnpm dlx @raynd/artx-create@0.2.0 test-binary-fix
cd test-binary-fix

# Should download binary successfully
npm install

# Should execute and build tokens
npx artx --version
npm run build

# Verify output exists
ls -la build/typography/
```

### Phase 2 Validation
```bash
# Test automated release workflow
cd /Users/akuthe01/Development/Internal/artx

# Create and push test tag
git tag v0.2.1-test
git push origin v0.2.1-test

# Monitor GitHub Actions workflow execution

# Test binary download from automated release
cd /tmp
pnpm dlx @raynd/artx-create test-automated
cd test-automated
npm install

# Clean up test release
git tag -d v0.2.1-test
git push origin :refs/tags/v0.2.1-test
gh release delete v0.2.1-test
```

### Phase 3 Validation
```bash
# Test new templates
cd /tmp
pnpm dlx @raynd/artx-create test-ux-improvements

# Verify new files exist
cat test-ux-improvements/.npmrc.example
cat test-ux-improvements/README.md | grep -A 5 "Prerequisites"
cat test-ux-improvements/README.md | grep -A 10 "Troubleshooting"
```

## Success Criteria

- ✅ **Phase 1**: Users can successfully run `pnpm dlx @raynd/artx-create my-project && cd my-project && npm install && npm run build` without manual intervention
- ✅ **Phase 2**: Creating a new release with a `vX.Y.Z` tag automatically builds and publishes binaries to GitHub Release
- ✅ **Phase 3**: New users understand GitHub Packages authentication requirements and have clear troubleshooting guidance

## Todos

See SQL todos table for detailed task tracking:
- `install-fix-phase1-*` - Phase 1 tasks (CRITICAL)
- `install-fix-phase2-*` - Phase 2 tasks (HIGH)
- `install-fix-phase3-*` - Phase 3 tasks (MEDIUM)

## Quick Reference

### Build Command for Binaries
```bash
cd packages/artx-cli

# macOS arm64 (M1/M2)
cargo build --release
tar -czf artx-darwin-arm64.tar.gz -C target/release artx

# macOS x64
rustup target add x86_64-apple-darwin
cargo build --release --target x86_64-apple-darwin
tar -czf artx-darwin-x64.tar.gz -C target/x86_64-apple-darwin/release artx

# Linux x64 (use Docker or Linux machine)
cargo build --release --target x86_64-unknown-linux-gnu
tar -czf artx-linux-x64.tar.gz -C target/x86_64-unknown-linux-gnu/release artx

# Windows x64 (use Windows machine or cross-compile)
cargo build --release --target x86_64-pc-windows-msvc
# Create zip instead of tar.gz for Windows
```

### Upload to Release
```bash
gh release upload v0.2.0 artx-darwin-arm64.tar.gz artx-darwin-x64.tar.gz artx-linux-x64.tar.gz
```

## Notes

### Why Post-Download (Not Bundled)?

This approach (download binaries post-install) is standard for CLI tools with native components:
- esbuild, swc, turbo all use this pattern
- Smaller initial package size
- No need for platform-specific npm packages

We just need to ensure binaries are actually published with releases.

### Alternative Approaches Considered

**Option: Bundle binary with package**
- Pros: No network request, works offline
- Cons: Larger package, need platform-specific packages
- Decision: Not worth the complexity for this project scale

**Option: Require Rust toolchain**
- Pros: Always builds from source, no binary distribution
- Cons: Requires Rust on every user machine (deal breaker)
- Decision: Pre-built binaries are the right approach

**Option: Shell script wrapper**
- Current: `packages/artx-cli/bin/artx` is a shell script
- Proposed: Rewrite as Node.js script for better error handling
- Rationale: Can check binary existence and show helpful errors

## Related Files

- `.prompt/FIX_FOR_BINARY_ISSUE.md` - Original manual workaround documentation
- `packages/artx-cli/scripts/postinstall.js` - Binary download logic
- `packages/artx-cli/package.json` - Package metadata and postinstall hook
- `packages/artx-create/src/scaffold.ts` - Project scaffolding logic
- `templates/*/package.json.hbs` - Template with artx-cli dependency

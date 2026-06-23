# Git-Flow Workflow Guide

Artx uses **git-flow** branching strategy with **conventional commits** for clean git history and automated releases.

## Branch Structure

```
main ─────────────────────────────── (stable, release-ready)
 ▲
 └─ [Release merges from develop]

develop ────────────────────────────── (active development)
 ▲
 ├─ feature/my-feature ────┐
 ├─ feature/new-tool ──────┤
 ├─ bugfix/auth-crash ─────┼──→ [Merge back to develop]
 └─ hotfix/security-patch ─┘

```

## Branch Naming Convention

- **`feature/description`** – New features (e.g., `feature/token-generator`)
- **`bugfix/description`** – Bug fixes (e.g., `bugfix/css-import-error`)
- **`hotfix/description`** – Critical production fixes (e.g., `hotfix/install-failure`)
- **`release/version`** – Release preparation (e.g., `release/0.5.0`)
- **`main`** – Production releases (protected)
- **`develop`** – Integration branch for next release

## Workflow

### Starting New Work

```bash
# Update develop to latest
git checkout develop
git pull origin develop

# Create feature branch from develop
git checkout -b feature/my-feature

# Make changes, commit with conventional commits
git add .
git commit -m "feat: add new token format support"

# Push to remote
git push origin feature/my-feature

# Create Pull Request on GitHub
# → Target: develop
```

### Commit Message Format

Follow **Conventional Commits** specification:

```
<type>(<scope>): <subject>

<body>

<footer>
```

**Types:**
- `feat` – A new feature
- `fix` – A bug fix
- `chore` – Build process, dependencies, tooling
- `docs` – Documentation changes
- `style` – Code formatting (no logic change)
- `refactor` – Code refactor (no feature/fix)
- `perf` – Performance improvement
- `test` – Test additions/changes
- `ci` – CI/CD configuration
- `revert` – Revert previous commit

**Examples:**
```bash
git commit -m "feat: add color token validation"
git commit -m "fix: resolve css import path issue"
git commit -m "docs: update installation guide"
git commit -m "chore: upgrade biome to 1.10.0"
```

### Creating a Release

```bash
# 1. Update main from develop
git checkout main
git pull origin main
git merge develop

# 2. Run release script (from main)
pnpm release

# Script will:
# - Prompt for version (or accept --patch/--minor/--major)
# - Update all package.json files
# - Create commit + annotated tag
# - Push to remote
```

### After Release

```bash
# 1. Sync develop with main
git checkout develop
git pull origin main
git merge main
git push origin develop

# 2. CI/CD automatically:
# - Builds binaries for all platforms
# - Creates GitHub Release
# - Publishes npm packages
```

## Git Hooks

### Pre-commit Hook (`prepare-commit-msg`)
- Validates branch name follows convention
- Rejects: `git commit` on invalid branch names
- Allowed branches: `main`, `develop`, `feature/*`, `bugfix/*`, `hotfix/*`, `release/*`

### Commit Message Hook (`commit-msg`)
- Validates conventional commit format
- Rejects non-compliant messages
- Enforces: type, subject, line length limits

## Best Practices

1. **Keep feature branches short-lived** (1-3 days, max 1 week)
2. **Rebase feature branches before merge** to keep history linear:
   ```bash
   git rebase develop
   git push origin feature/my-feature --force
   ```
3. **Use descriptive commit messages** – future you will thank you
4. **One feature per branch** – easier to revert if needed
5. **Review PRs before merging** – catch issues early
6. **Squash minor commits** if helpful:
   ```bash
   git rebase -i develop
   ```

## Common Tasks

### Update feature branch with latest develop
```bash
git fetch origin
git rebase origin/develop
git push origin feature/my-feature --force
```

### Discard local changes on a branch
```bash
git reset --hard origin/branch-name
```

### Delete local and remote branch
```bash
git branch -D feature/my-feature
git push origin --delete feature/my-feature
```

### Merge develop into main (for release)
```bash
git checkout main
git pull origin main
git merge develop
pnpm release
```

## Release Checklist

- [ ] All PRs merged to develop
- [ ] Develop tested and working
- [ ] Update CHANGELOG (if maintained)
- [ ] Merge develop → main
- [ ] Run `pnpm release` from main
- [ ] Verify CI/CD workflow completes
- [ ] Check GitHub Releases page
- [ ] Sync develop with main post-release

## Troubleshooting

**"Invalid branch name" error:**
```bash
# Create branch with correct naming
git branch -m old-name feature/new-name
git push origin -u feature/new-name
```

**"Commit does not follow conventional format" error:**
```bash
# Amend last commit with correct format
git commit --amend -m "feat: correct message"
git push --force
```

**"Not on main branch for release" error:**
```bash
git checkout main
git pull origin main
pnpm release
```

## Reference

- [Conventional Commits](https://www.conventionalcommits.org/)
- [Git-Flow Model](https://nvie.com/posts/a-successful-git-branching-model/)
- [Semantic Versioning](https://semver.org/)

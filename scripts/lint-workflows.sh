#!/bin/sh
# Lints GitHub Actions workflow YAML with actionlint.
#
# actionlint has no official npm package, so it can't be a pnpm devDependency
# like Biome. Locally it's best-effort: if it's not installed, warn and skip
# instead of blocking unrelated commits (CI runs it unconditionally via
# raven-actions/actionlint in .github/workflows/ci.yml, so real errors are
# still caught before merge either way).
#
# Usage: lint-workflows.sh [file ...]   (defaults to .github/workflows/)
set -e

if ! command -v actionlint >/dev/null 2>&1; then
	echo "⚠️  actionlint not installed, skipping local workflow lint (CI still checks this)."
	echo "    Install: brew install actionlint  (or: go install github.com/rhysd/actionlint/cmd/actionlint@latest)"
	exit 0
fi

if [ "$#" -gt 0 ]; then
	actionlint "$@"
else
	actionlint .github/workflows/*.yml
fi

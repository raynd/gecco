#!/bin/sh
# Type-checks every example and the standalone components sandbox (each is its own
# isolated pnpm project, excluded from the root workspace, so this can't be a
# root-level `tsc` invocation).
#
# CI already runs `pnpm typecheck` per example as its own step, but that only
# catches type errors after a push. This exists so the same class of error
# (e.g. a stale/missing @build/* manifest shim, a workspace resolving the
# wrong React types) is caught locally, before commit.
#
# Skips an example gracefully (with a hint) if its dependencies aren't
# installed locally, rather than blocking commits unrelated to that example --
# CI is the enforced backstop either way.
#
# Usage: typecheck-examples.sh [project-dir ...]
#   (defaults to the three Storybooks and nodejs/apps/components-sandbox)
set -e

if [ "$#" -gt 0 ]; then
	examples="$*"
else
	examples="examples/storybook-dtcg examples/storybook-figma examples/storybook-modular-scale nodejs/apps/components-sandbox"
fi

status=0
for dir in $examples; do
	name=$(basename "$dir")
	if [ ! -d "$dir/node_modules" ]; then
		echo "⚠️  $name: dependencies not installed, skipping (run 'pnpm install' in $dir)."
		continue
	fi
	echo "📝 Type checking $name..."
	if ! (cd "$dir" && pnpm --silent typecheck); then
		status=1
	fi
done

exit $status

# 0012: Give Cargo and pnpm their own workspace roots

The Git repository is not a package. Cargo resolves the two engines, CLI and
shared crates from `rust/Cargo.toml`; pnpm resolves its tooling, apps and
distributions from `nodejs/pnpm-workspace.yaml`. Each lockfile belongs beside
its manifest. `nodejs/` describes the build and distribution toolchain, not a
requirement to run a static site or browser component on a Node.js server.

Keep the three Storybooks and the sandbox independent pnpm projects.
Keep package-specific TypeScript and Biome configs local; share Biome policy
from `nodejs/`. Git hooks live in `scripts/git-hooks/` because they operate on
the whole worktree, including Cargo and Actions. Husky, commitlint and
lint-staged are installed by the Node workspace. Cross-stack release and
verification scripts stay in `scripts/` regardless of implementation language.

There are no forwarding root manifests. From the Git root use
`pnpm --dir nodejs install --frozen-lockfile` and
`cargo test --manifest-path rust/Cargo.toml --locked --workspace`.
Native checkout builds use `rust/target/`; installed commands, published
package names and release archive names do not change. Manual release jobs
select the workspaces from the checked-out tag, not the current branch.

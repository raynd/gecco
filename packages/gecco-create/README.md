# @raynd/gecco-create

Scaffold Gecco projects for new or existing frontend apps.

## Usage

```bash
pnpm dlx @raynd/gecco-create
pnpm dlx @raynd/gecco-create --mode integrate --template minimal --prefix ds
pnpm dlx @raynd/gecco-create --no-template --prefix ds
```

## Modes

| Mode | What it does |
| --- | --- |
| `standalone` | Creates a new project folder |
| `integrate` | Sets up Gecco in the current project |

## Templates

| Template | Description |
| --- | --- |
| `default` | YAML, full setup |
| `minimal` | YAML, smaller setup |
| `default-json` | JSON DTCG variant of `default` |
| `minimal-json` | JSON DTCG variant of `minimal` |
| `none` | Config/scripts only |

## Integration mode

Use `--mode integrate` in an existing project. Gecco will:

1. Detect the package manager and framework.
2. Suggest output paths per domain.
3. Merge `package.json` scripts and devDependencies.
4. Write `gecco.config.yaml` and token files without creating a new root folder.

## No-template mode

Use `--no-template` when you already own the token source. Gecco will scaffold:

- `package.json`
- `gecco.config.yaml`
- `README.md`
- `.gitignore`
- `.npmrc.example`
- `pnpm-workspace.yaml`

## Help

```bash
pnpm dlx @raynd/gecco-create --help
```

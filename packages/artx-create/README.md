# @raynd/artx-create

Scaffold Artx projects for new or existing frontend apps.

## Usage

```bash
pnpm dlx @raynd/artx-create
pnpm dlx @raynd/artx-create --mode integrate --template minimal --prefix ds
pnpm dlx @raynd/artx-create --no-template --prefix ds
```

## Modes

| Mode | What it does |
| --- | --- |
| `standalone` | Creates a new project folder |
| `integrate` | Sets up Artx in the current project |

## Templates

| Template | Description |
| --- | --- |
| `default` | YAML, full setup |
| `minimal` | YAML, smaller setup |
| `default-json` | JSON DTCG variant of `default` |
| `minimal-json` | JSON DTCG variant of `minimal` |
| `none` | Config/scripts only |

## Integration mode

Use `--mode integrate` in an existing project. Artx will:

1. Detect the package manager and framework.
2. Suggest output paths per domain.
3. Merge `package.json` scripts and devDependencies.
4. Write `artx.config.yaml` and token files without creating a new root folder.

## No-template mode

Use `--no-template` when you already own the token source. Artx will scaffold:

- `package.json`
- `artx.config.yaml`
- `README.md`
- `.gitignore`
- `.npmrc.example`
- `pnpm-workspace.yaml`

## Help

```bash
pnpm dlx @raynd/artx-create --help
```

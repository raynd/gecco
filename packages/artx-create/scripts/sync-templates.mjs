import { cpSync, existsSync, mkdirSync, rmSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

const packageRoot = join(__dirname, '..');
const sourceTemplates = join(packageRoot, '..', '..', 'templates');
const targetTemplates = join(packageRoot, 'templates');

if (!existsSync(sourceTemplates)) {
  throw new Error(`Templates source directory not found: ${sourceTemplates}`);
}

rmSync(targetTemplates, { recursive: true, force: true });
mkdirSync(targetTemplates, { recursive: true });
cpSync(sourceTemplates, targetTemplates, { recursive: true });

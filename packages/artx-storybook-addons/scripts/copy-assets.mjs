import { cp, mkdir } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const packageDir = resolve(fileURLToPath(new URL('..', import.meta.url)));
const styles = [
  'ColorPalette/ColorPalette.module.css',
  'InspectionControls/InspectionControls.module.css',
  'SpacingScale/SpacingScale.module.css',
  'SpacingSpecimen/SpacingSpecimen.module.css',
  'TypeSpecimen/TypeSpecimen.module.css',
];

for (const style of styles) {
  const destination = resolve(packageDir, 'dist', style);
  await mkdir(dirname(destination), { recursive: true });
  await cp(resolve(packageDir, 'src', style), destination);
}

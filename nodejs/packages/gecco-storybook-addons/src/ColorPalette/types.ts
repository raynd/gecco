import type { ManifestGroup, ManifestProperty, ManifestToken, ManifestValue } from '../manifest.js';

export interface ColorPaletteShade {
  name: string;
  value: string;
  cssVar?: string;
}

export type ColorPaletteManifestToken = ManifestToken<
  ManifestProperty<Pick<ManifestValue, 'value'>>
>;

export interface ColorPaletteManifest {
  generatorVersion: string;
  groups: ManifestGroup<ColorPaletteManifestToken>[];
}

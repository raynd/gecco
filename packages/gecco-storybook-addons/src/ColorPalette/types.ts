export interface ColorPaletteManifestValue {
  value: string;
}

export interface ColorPaletteShade {
  name: string;
  value: string;
  cssVar?: string;
}

export interface ColorPaletteManifestProperty {
  cssVar?: string;
  values: Record<string, ColorPaletteManifestValue>;
}

export interface ColorPaletteManifestToken {
  name: string;
  cssVar?: string;
  properties: Record<string, ColorPaletteManifestProperty>;
}

export interface ColorPaletteManifestGroup {
  name: string;
  tokens: ColorPaletteManifestToken[];
}

export interface ColorPaletteManifest {
  generatorVersion: string;
  groups: ColorPaletteManifestGroup[];
}

export interface SpacingSpecimenManifestValue {
  value: string;
  px?: string;
}

export interface SpacingSpecimenManifestProperty {
  cssVar?: string;
  values: Record<string, SpacingSpecimenManifestValue>;
}

export interface SpacingSpecimenManifestToken {
  name: string;
  cssVar?: string;
  properties: Record<string, SpacingSpecimenManifestProperty>;
}

export interface SpacingSpecimenManifestGroup {
  name: string;
  tokens: SpacingSpecimenManifestToken[];
}

export interface SpacingSpecimenManifest {
  generatorVersion: string;
  generatedAt: string;
  viewports?: Array<{ name: string; minWidth: string }>;
  groups: SpacingSpecimenManifestGroup[];
}

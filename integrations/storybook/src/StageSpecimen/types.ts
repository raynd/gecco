export interface StageSpecimenManifestValue {
  value: string;
  px?: string;
}

export interface StageSpecimenManifestProperty {
  cssVar?: string;
  values: Record<string, StageSpecimenManifestValue>;
}

export interface StageSpecimenManifestToken {
  name: string;
  description?: string;
  cssVar: string;
  properties: Record<string, StageSpecimenManifestProperty>;
}

export interface StageSpecimenViewport {
  name: string;
  minWidth: string;
}

export interface StageSpecimenManifestGroup {
  name: string;
  tokens: StageSpecimenManifestToken[];
}

export interface StageSpecimenManifest {
  generatorVersion: string;
  viewports: StageSpecimenViewport[];
  groups: StageSpecimenManifestGroup[];
}

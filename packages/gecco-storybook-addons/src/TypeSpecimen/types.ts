export interface TypeSpecimenManifestValue {
  value: string;
  px?: string;
}

export interface TypeSpecimenManifestProperty {
  cssVar?: string;
  values: Record<string, TypeSpecimenManifestValue>;
}

export interface TypeSpecimenManifestToken {
  name: string;
  properties: Record<string, TypeSpecimenManifestProperty>;
}

export interface TypeSpecimenScale {
  name: string;
  ratio: number;
}

export interface TypeSpecimenViewport {
  name: string;
  minWidth: string;
}

export interface TypeSpecimenManifestGroup {
  name: string;
  tokens: TypeSpecimenManifestToken[];
}

export interface TypeSpecimenManifest {
  generatorVersion: string;
  scale?: TypeSpecimenScale;
  viewports: TypeSpecimenViewport[];
  groups: TypeSpecimenManifestGroup[];
}

import type { ManifestGroup, ManifestToken, ManifestViewport } from '../manifest.js';

export type TypeSpecimenManifestToken = Pick<ManifestToken, 'name' | 'properties'>;

export interface TypeSpecimenScale {
  name: string;
  ratio: number;
}

export interface TypeSpecimenManifest {
  generatorVersion: string;
  scale?: TypeSpecimenScale;
  viewports: ManifestViewport[];
  groups: ManifestGroup<TypeSpecimenManifestToken>[];
}

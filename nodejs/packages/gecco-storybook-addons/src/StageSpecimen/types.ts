import type { ManifestGroup, ManifestToken, ManifestViewport } from '../manifest.js';

interface StageSpecimenManifestToken extends ManifestToken {
  description?: string;
  cssVar: string;
}

export interface StageSpecimenManifest {
  generatorVersion: string;
  viewports: ManifestViewport[];
  groups: ManifestGroup<StageSpecimenManifestToken>[];
}

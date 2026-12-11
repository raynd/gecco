import type { ManifestGroup, ManifestToken, ManifestViewport } from '../manifest.js';

export type {
  ManifestToken as SpacingSpecimenManifestToken,
  ManifestValue as SpacingSpecimenManifestValue,
} from '../manifest.js';

export interface SpacingSpecimenManifest {
  generatorVersion: string;
  generatedAt: string;
  viewports?: ManifestViewport[];
  groups: ManifestGroup<ManifestToken>[];
}

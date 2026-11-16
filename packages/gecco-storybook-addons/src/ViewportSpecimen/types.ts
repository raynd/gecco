import type { ManifestViewport } from '../CurrentViewport/types.js';

export interface ViewportSpecimenManifest {
  generatorVersion: string;
  generatedAt: string;
  viewports: ManifestViewport[];
}

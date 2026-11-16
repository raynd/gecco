import type { ManifestViewport } from '../CurrentViewport/types.js';

export interface ViewportSpecimenManifest {
  artxVersion: string;
  generatedAt: string;
  viewports: ManifestViewport[];
}

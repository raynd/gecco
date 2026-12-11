import type {
  ManifestGroup,
  ManifestProperty,
  ManifestToken,
  ManifestViewport,
} from '../manifest.js';

export type { ManifestValue as SpacingScaleManifestValue } from '../manifest.js';
export type SpacingScaleManifestToken = ManifestToken<Pick<ManifestProperty, 'values'>>;

export interface SpacingScaleManifest {
  generatorVersion: string;
  generatedAt: string;
  viewports?: ManifestViewport[];
  groups: ManifestGroup<SpacingScaleManifestToken>[];
}

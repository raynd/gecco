export interface SpacingScaleManifestValue {
  value: string;
  px?: string;
}

export interface SpacingScaleManifestProperty {
  values: Record<string, SpacingScaleManifestValue>;
}

export interface SpacingScaleManifestToken {
  name: string;
  cssVar?: string;
  properties: Record<string, SpacingScaleManifestProperty>;
}

export interface SpacingScaleManifestGroup {
  name: string;
  tokens: SpacingScaleManifestToken[];
}

export interface SpacingScaleManifest {
  generatorVersion: string;
  generatedAt: string;
  viewports?: Array<{ name: string; minWidth: string }>;
  groups: SpacingScaleManifestGroup[];
}

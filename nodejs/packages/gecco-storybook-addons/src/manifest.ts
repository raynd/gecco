// Shared projections for specimen inputs, not a validator for the full wire schema.
export interface ManifestValue {
  value: string;
  px?: string;
}

export interface ManifestProperty<Value = ManifestValue> {
  cssVar?: string;
  values: Record<string, Value>;
}

export interface ManifestToken<Property = ManifestProperty> {
  name: string;
  cssVar?: string;
  properties: Record<string, Property>;
}

export interface ManifestGroup<Token> {
  name: string;
  tokens: Token[];
}

export interface ManifestViewport {
  name: string;
  minWidth: string;
}

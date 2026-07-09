/**
 * TypeScript types for the artx manifest schema.
 *
 * These types mirror the Rust structs in `crates/renderer/manifest/src/schema.rs`.
 * The manifest is the stable data contract between artx and any downstream consumer.
 *
 * @see https://artx.dev/schemas/manifest/v1.json
 */

/** A single value at a specific viewport (or "static" for non-responsive tokens). */
export interface ManifestValue {
	/** The token value string, e.g. "1.618rem", "#25408F", "0.5rem" */
	value: string;
	/** Pre-computed pixel equivalent, e.g. "25.89px". Null for unitless values. */
	px?: string;
}

/** A CSS property with viewport-keyed values. */
export interface ManifestProperty {
	/** The CSS working variable (responsive, no viewport suffix). */
	cssVar?: string;
	/** Values keyed by viewport name ("vps", "vpm", ...) or "static". */
	values: Record<string, ManifestValue>;
}

/** WCAG 2.1 contrast data for a color token. */
export interface ManifestWcag {
	contrastOnBlack: number;
	contrastOnWhite: number;
	aaNormalOnBlack: boolean;
	aaLargeOnBlack: boolean;
	aaaNormalOnBlack: boolean;
	aaNormalOnWhite: boolean;
	aaLargeOnWhite: boolean;
	aaaNormalOnWhite: boolean;
}

/** A single design token with all its property values. */
export interface ManifestToken {
	name: string;
	description?: string;
	/** Scale step index for tokens derived from a modular scale. */
	step?: number;
	/** The CSS working variable name, e.g. "--ds-type-h1-font-size" */
	cssVar?: string;
	/** Per-property definitions. Keys are CSS property names or shade numbers. */
	properties: Record<string, ManifestProperty>;
	/** WCAG contrast data — present for color tokens only. */
	wcag?: ManifestWcag;
}

/** A named group of tokens within a domain. */
export interface ManifestGroup {
	name: string;
	tokens: ManifestToken[];
}

/** Viewport definition with min-width breakpoint. */
export interface ManifestViewport {
	name: string;
	minWidth: string;
}

/** Modular scale metadata. */
export interface ManifestScale {
	name: string;
	ratio: number;
	base: string;
	baseUnit: string;
}

/** Top-level versioned manifest envelope. One manifest per artx domain. */
export interface Manifest {
	$schema: string;
	version: string;
	generatedAt: string;
	artxVersion: string;
	domain: string;
	prefix: string;
	subject: string;
	scale?: ManifestScale;
	viewports: ManifestViewport[];
	groups: ManifestGroup[];
}

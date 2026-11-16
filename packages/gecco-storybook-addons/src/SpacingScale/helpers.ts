import { orderViewportNamesByMinWidth } from '../CurrentViewport/types.js';
import type {
  SpacingScaleManifest,
  SpacingScaleManifestToken,
  SpacingScaleManifestValue,
} from './types.js';

export interface SpacingScaleValue extends SpacingScaleManifestValue {
  viewport: string;
  isStatic: boolean;
}

function getDiscoveredViewports(manifest: SpacingScaleManifest): string[] {
  return manifest.groups
    .flatMap(({ tokens }) => tokens)
    .flatMap((token) => Object.values(token.properties))
    .flatMap((property) => Object.keys(property.values))
    .filter((viewport) => viewport !== 'static');
}

export function getOrderedViewports(manifest: SpacingScaleManifest): string[] {
  return orderViewportNamesByMinWidth(manifest.viewports ?? [], getDiscoveredViewports(manifest));
}

export function getTokenValues(
  token: SpacingScaleManifestToken,
  orderedViewports: string[],
): SpacingScaleValue[] {
  const property = Object.values(token.properties)[0];
  if (!property) return [];

  const values = property.values;
  const responsiveViewports = [
    ...orderedViewports.filter((viewport) => values[viewport]),
    ...Object.keys(values).filter(
      (viewport) => viewport !== 'static' && !orderedViewports.includes(viewport),
    ),
  ];

  if (responsiveViewports.length > 0) {
    return responsiveViewports.map((viewport) => ({
      ...values[viewport],
      viewport,
      isStatic: false,
    }));
  }

  if (values.static) {
    return [{ ...values.static, viewport: 'static', isStatic: true }];
  }

  return Object.entries(values).map(([viewport, value]) => ({
    ...value,
    viewport,
    isStatic: false,
  }));
}

function toPixels(value: SpacingScaleManifestValue | undefined): number {
  if (!value) return Number.NEGATIVE_INFINITY;

  const amount = Number.parseFloat(value.px ?? value.value);
  if (!Number.isFinite(amount)) return Number.NEGATIVE_INFINITY;
  if (!value.px && /r?em\s*$/.test(value.value)) return amount * 16;
  return amount;
}

export function getReferencePx(
  token: SpacingScaleManifestToken,
  referenceViewport?: string,
): number {
  const values = getTokenValues(token, referenceViewport ? [referenceViewport] : []);
  const value =
    values.find(({ viewport }) => viewport === referenceViewport) ??
    values.find(({ isStatic }) => isStatic) ??
    values[0];

  return toPixels(value);
}

export function sortTokensByReference(
  tokens: SpacingScaleManifestToken[],
  referenceViewport?: string,
): SpacingScaleManifestToken[] {
  return [...tokens].sort(
    (a, b) => getReferencePx(a, referenceViewport) - getReferencePx(b, referenceViewport),
  );
}

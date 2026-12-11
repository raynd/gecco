import { orderViewportNamesByMinWidth } from '../CurrentViewport/types.js';
import type {
  SpacingSpecimenManifest,
  SpacingSpecimenManifestToken,
  SpacingSpecimenManifestValue,
} from './types.js';

export interface SpacingValue extends SpacingSpecimenManifestValue {
  viewport: string;
  isStatic: boolean;
}

export interface SpecimenRowModel {
  key: string;
  label: string;
  cssVar?: string;
  values: SpacingValue[];
}

function getDiscoveredViewports(manifest: SpacingSpecimenManifest): string[] {
  return manifest.groups
    .flatMap(({ tokens }) => tokens)
    .flatMap((token) => Object.values(token.properties))
    .flatMap((property) => Object.keys(property.values))
    .filter((viewport) => viewport !== 'static');
}

export function getOrderedViewports(manifest: SpacingSpecimenManifest): string[] {
  return orderViewportNamesByMinWidth(manifest.viewports ?? [], getDiscoveredViewports(manifest));
}

function getPropertyValues(
  values: Record<string, SpacingSpecimenManifestValue>,
  orderedViewports: string[],
): SpacingValue[] {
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

export function buildTokenRows(
  token: SpacingSpecimenManifestToken,
  orderedViewports: string[],
): SpecimenRowModel[] {
  const propertyEntries = Object.entries(token.properties);
  const isSingleValueProperty = propertyEntries.length === 1 && propertyEntries[0][0] === 'value';

  return propertyEntries.flatMap(([propertyName, property]) => {
    const values = getPropertyValues(property.values, orderedViewports);
    if (values.length === 0) return [];

    return [
      {
        key: `${token.name}.${propertyName}`,
        label: isSingleValueProperty ? token.name : `${token.name} · ${propertyName}`,
        cssVar: property.cssVar ?? token.cssVar,
        values,
      },
    ];
  });
}

function toPixels(value: SpacingValue | undefined): number {
  if (!value) return Number.NEGATIVE_INFINITY;

  const amount = Number.parseFloat(value.px ?? value.value);
  if (!Number.isFinite(amount)) return Number.NEGATIVE_INFINITY;
  if (!value.px && /r?em\s*$/.test(value.value)) return amount * 16;
  return amount;
}

function getReferenceValue(
  row: SpecimenRowModel,
  referenceViewport?: string,
): SpacingValue | undefined {
  return (
    row.values.find(({ viewport }) => viewport === referenceViewport) ??
    row.values.find(({ isStatic }) => isStatic) ??
    row.values[0]
  );
}

export function sortRowsByReference(
  rows: SpecimenRowModel[],
  referenceViewport?: string,
): SpecimenRowModel[] {
  return [...rows].sort(
    (a, b) =>
      toPixels(getReferenceValue(a, referenceViewport)) -
      toPixels(getReferenceValue(b, referenceViewport)),
  );
}

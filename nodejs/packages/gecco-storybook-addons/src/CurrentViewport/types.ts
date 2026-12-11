import type { ManifestViewport } from '../manifest.js';

export type { ManifestViewport } from '../manifest.js';

export interface CurrentViewportSnapshot {
  name?: string;
  width: number;
  height: number;
}

export const CURRENT_VIEWPORT_GLOBALS = {
  name: 'currentViewport',
  width: 'currentViewportWidth',
  height: 'currentViewportHeight',
} as const;

function isManifestViewport(viewport: unknown): viewport is ManifestViewport {
  return (
    typeof viewport === 'object' &&
    viewport !== null &&
    'name' in viewport &&
    typeof viewport.name === 'string' &&
    'minWidth' in viewport &&
    typeof viewport.minWidth === 'string'
  );
}

function getMinWidthInPixels(minWidth: string): number | undefined {
  const match = /^(\d+(?:\.\d+)?)\s*(px|rem|em)?$/i.exec(minWidth.trim());
  if (!match) return undefined;

  const amount = Number(match[1]);
  const unit = match[2]?.toLowerCase();
  return unit === 'rem' || unit === 'em' ? amount * 16 : amount;
}

export function orderViewportNamesByMinWidth(
  viewports: ManifestViewport[],
  additionalNames: string[] = [],
): string[] {
  const ordered = viewports
    .map((viewport, index) => ({
      name: viewport.name,
      minWidth: getMinWidthInPixels(viewport.minWidth),
      index,
    }))
    .sort((a, b) => {
      if (a.minWidth === undefined) return b.minWidth === undefined ? a.index - b.index : 1;
      if (b.minWidth === undefined) return -1;
      return a.minWidth - b.minWidth || a.index - b.index;
    });

  return [...new Set([...ordered.map(({ name }) => name), ...additionalNames])];
}

export function getCurrentViewportName(
  viewports: ManifestViewport[],
  width: number,
): string | undefined {
  const ordered = viewports
    .map((viewport, index) => ({
      name: viewport.name,
      minWidth: getMinWidthInPixels(viewport.minWidth),
      index,
    }))
    .filter(
      (viewport): viewport is { name: string; minWidth: number; index: number } =>
        viewport.minWidth !== undefined,
    )
    .sort((a, b) => a.minWidth - b.minWidth || a.index - b.index);
  const current = ordered.filter((viewport) => viewport.minWidth <= width).pop();
  return current?.name ?? ordered[0]?.name;
}

export function getManifestViewports(args: unknown): ManifestViewport[] {
  if (typeof args !== 'object' || args === null) return [];

  const manifest = (args as Record<string, unknown>).manifest;
  if (typeof manifest !== 'object' || manifest === null) return [];

  const viewports = (manifest as Record<string, unknown>).viewports;
  if (!Array.isArray(viewports)) return [];

  return viewports.every(isManifestViewport) ? viewports : viewports.filter(isManifestViewport);
}

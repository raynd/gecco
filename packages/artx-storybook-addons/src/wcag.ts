/**
 * WCAG 2.1 contrast utilities — computed in the browser from hex values.
 *
 * These functions mirror the Rust implementation in `crates/renderer/manifest/src/wcag.rs`.
 * Used for per-shade contrast computation in the ColorPalette story.
 *
 * @see https://www.w3.org/TR/WCAG21/#dfn-relative-luminance
 * @see https://www.w3.org/TR/WCAG21/#dfn-contrast-ratio
 */

function parseHex(hex: string): [number, number, number] | null {
  const h = hex.replace('#', '');
  if (h.length === 3) {
    const r = parseInt(h[0] + h[0], 16);
    const g = parseInt(h[1] + h[1], 16);
    const b = parseInt(h[2] + h[2], 16);
    return [r, g, b];
  }
  if (h.length === 6) {
    const r = parseInt(h.slice(0, 2), 16);
    const g = parseInt(h.slice(2, 4), 16);
    const b = parseInt(h.slice(4, 6), 16);
    return [r, g, b];
  }
  return null;
}

function linearize(c: number): number {
  const s = c / 255;
  return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
}

function relativeLuminance(r: number, g: number, b: number): number {
  return 0.2126 * linearize(r) + 0.7152 * linearize(g) + 0.0722 * linearize(b);
}

function contrastRatio(l1: number, l2: number): number {
  const lighter = Math.max(l1, l2);
  const darker = Math.min(l1, l2);
  return (lighter + 0.05) / (darker + 0.05);
}

export interface WcagResult {
  contrastOnWhite: number;
  contrastOnBlack: number;
  aaNormalOnWhite: boolean;
  aaLargeOnWhite: boolean;
  aaaNormalOnWhite: boolean;
  aaNormalOnBlack: boolean;
  aaLargeOnBlack: boolean;
  aaaNormalOnBlack: boolean;
}

/** Compute WCAG 2.1 contrast ratios for a hex color against white and black. */
export function computeWcag(hex: string): WcagResult | null {
  const rgb = parseHex(hex);
  if (!rgb) return null;
  const [r, g, b] = rgb;
  const l = relativeLuminance(r, g, b);
  const white = contrastRatio(l, 1.0);
  const black = contrastRatio(l, 0.0);
  return {
    contrastOnWhite: Math.round(white * 100) / 100,
    contrastOnBlack: Math.round(black * 100) / 100,
    aaNormalOnWhite: white >= 4.5,
    aaLargeOnWhite: white >= 3.0,
    aaaNormalOnWhite: white >= 7.0,
    aaNormalOnBlack: black >= 4.5,
    aaLargeOnBlack: black >= 3.0,
    aaaNormalOnBlack: black >= 7.0,
  };
}

/** Determine if white or black text gives better contrast on a background color. */
export function textOnBackground(bgHex: string): 'white' | 'black' {
  const rgb = parseHex(bgHex);
  if (!rgb) return 'black';
  const [r, g, b] = rgb;
  const l = relativeLuminance(r, g, b);
  return contrastRatio(l, 1.0) >= contrastRatio(l, 0.0) ? 'white' : 'black';
}

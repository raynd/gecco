import type {
  ColorPaletteManifest,
  ColorPaletteManifestToken,
  ColorPaletteShade,
} from './types.js';

interface PaletteToken {
  groupName: string;
  token: ColorPaletteManifestToken;
}

const PALETTE_ORDER = ['ink', 'gold', 'neutral', 'semantic'];
const HEX_COLOR_PATTERN = /^#(?:[\da-f]{3,4}|[\da-f]{6}|[\da-f]{8})$/i;

export function getOrderedTokens(manifest: ColorPaletteManifest): PaletteToken[] {
  return manifest.groups
    .flatMap(({ name: groupName, tokens }) => tokens.map((token) => ({ groupName, token })))
    .sort((a, b) => {
      const aOrder = PALETTE_ORDER.indexOf(a.token.name);
      const bOrder = PALETTE_ORDER.indexOf(b.token.name);

      if (aOrder !== -1 || bOrder !== -1) {
        if (aOrder === -1) return 1;
        if (bOrder === -1) return -1;
        return aOrder - bOrder;
      }

      return a.groupName.localeCompare(b.groupName) || a.token.name.localeCompare(b.token.name);
    });
}

export function getOrderedShades(token: ColorPaletteManifestToken): ColorPaletteShade[] {
  return Object.entries(token.properties)
    .flatMap(([name, property]) => {
      const value =
        property.values.static ?? property.values.light ?? Object.values(property.values)[0];
      const color = value?.value;

      if (!color || !HEX_COLOR_PATTERN.test(color)) return [];

      return [
        {
          name,
          value: color,
          cssVar: property.cssVar ?? (name === 'value' ? token.cssVar : undefined),
        },
      ];
    })
    .sort((a, b) => {
      const aNumber = Number(a.name);
      const bNumber = Number(b.name);
      const aIsNumber = a.name.trim() !== '' && Number.isFinite(aNumber);
      const bIsNumber = b.name.trim() !== '' && Number.isFinite(bNumber);

      if (aIsNumber && bIsNumber) return aNumber - bNumber;
      if (aIsNumber) return -1;
      if (bIsNumber) return 1;
      return a.name.localeCompare(b.name);
    });
}

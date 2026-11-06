import '../sb-variables.css';
import styles from './ColorPalette.module.css';
import type { ColorPaletteManifest, ColorPaletteManifestToken } from './types.js';

interface ColorPaletteProps {
  manifest: ColorPaletteManifest;
}

const PALETTE_ORDER = ['ink', 'gold', 'neutral', 'semantic'];

/// Convert camelCase to kebab-case */
function toKebabCase(str: string): string {
  // Handle consecutive capitals (e.g., "CSS" -> "css")
  return str
    .replace(/([a-z0-9])([A-Z])/g, '$1-$2')
    .replace(/([A-Z]+)([A-Z][a-z])/g, '$1-$2')
    .toLowerCase();
}

function ColorSwatch({ hex, shade, cssVar }: { hex: string; shade: string; cssVar: string }) {
  // Determine text color for contrast on the swatch background
  const getTextColor = (bgHex: string) => {
    // Simple heuristic: darker backgrounds get white text, lighter get black
    const h = bgHex.replace('#', '');
    const r = parseInt(h.slice(0, 2), 16);
    const g = parseInt(h.slice(2, 4), 16);
    const b = parseInt(h.slice(4, 6), 16);
    // YIQ formula for brightness
    const yiq = (r * 299 + g * 587 + b * 114) / 1000;
    return yiq >= 128 ? '#0a0a14' : '#ffffff';
  };

  const textColor = getTextColor(hex);

  // Convert camelCase property name to kebab-case for CSS variable display
  const displayVar = cssVar ? toKebabCase(cssVar) : '';

  return (
    <div className={styles.swatch}>
      <div className={styles.swatchColor} style={{ background: hex }} title={`${shade}: ${hex}`}>
        <span className={styles.swatchHex} style={{ color: textColor }}>
          {shade}
        </span>
      </div>
      <div className={styles.swatchMeta}>
        <dl className={styles.legendList}>
          <div className={styles.legendItem}>
            <dt>Value</dt>
            <dd>{hex}</dd>
          </div>
          {displayVar && (
            <div className={styles.legendItem}>
              <dt>CSS Variable</dt>
              <dd>{displayVar}</dd>
            </div>
          )}
        </dl>
      </div>
    </div>
  );
}

function extractShades(
  token: ColorPaletteManifestToken,
): Array<{ shade: string; hex: string; cssVar: string }> {
  return Object.entries(token.properties)
    .map(([shade, prop]) => {
      // Colors are currently static; fall through to first value for future extensibility
      const val = prop.values.static ?? prop.values.light ?? Object.values(prop.values)[0];
      return {
        shade,
        hex: val?.value ?? '',
        cssVar: prop.cssVar ?? (shade === 'value' ? token.cssVar : undefined) ?? '',
      };
    })
    .filter((s) => s.hex.startsWith('#'))
    .sort((a, b) => {
      const na = Number(a.shade);
      const nb = Number(b.shade);
      if (!Number.isNaN(na) && !Number.isNaN(nb)) return na - nb;
      return a.shade.localeCompare(b.shade);
    });
}

/**
 * Flatten every token from every manifest group into a single, ordered list
 * of palette entries. `PALETTE_ORDER` is only a sort *hint* for the
 * hand-authored DTCG example (ink/gold/neutral/semantic). Group names depend
 * on token paths and the configured subject, so neither groups nor palette
 * names may be used as an allow-list here.
 */
function getOrderedTokens(
  manifest: ColorPaletteManifest,
): Array<{ groupName: string; token: ColorPaletteManifestToken }> {
  const entries = manifest.groups.flatMap((group) =>
    group.tokens.map((token) => ({ groupName: group.name, token })),
  );

  return entries.sort((a, b) => {
    const ai = PALETTE_ORDER.indexOf(a.token.name);
    const bi = PALETTE_ORDER.indexOf(b.token.name);
    if (ai !== -1 || bi !== -1) {
      if (ai === -1) return 1;
      if (bi === -1) return -1;
      return ai - bi;
    }
    // Neither token name is a known DTCG name — keep tokens grouped
    // together by their manifest group, then alphabetical within it.
    if (a.groupName !== b.groupName) return a.groupName.localeCompare(b.groupName);
    return a.token.name.localeCompare(b.token.name);
  });
}

export function ColorPalette({ manifest }: ColorPaletteProps) {
  const orderedTokens = getOrderedTokens(manifest);

  // Check if multiple groups exist (only for disambiguation)
  const hasMultipleGroups = new Set(orderedTokens.map((entry) => entry.groupName)).size > 1;

  return (
    <div className="sb-container">
      {/* Header */}
      <header className="sb-header">
        <h1 className="sb-header-title">Color Palette</h1>
      </header>

      {/* Palette groups — one section per token, across all manifest groups */}
      {orderedTokens.map(({ groupName, token }) => {
        const shades = extractShades(token);
        if (shades.length === 0) return null;
        return (
          <div key={`${groupName}/${token.name}`} className="sb-group">
            <div className="sb-group-header">
              <span className="sb-group-name">
                {hasMultipleGroups ? `${groupName} · ${token.name}` : token.name}
              </span>
              <span className="sb-group-count">{shades.length} shades</span>
            </div>
            <div className="sb-specimen-grid">
              {shades.map(({ shade, hex, cssVar }) => (
                <ColorSwatch key={shade} shade={shade} hex={hex} cssVar={cssVar} />
              ))}
            </div>
          </div>
        );
      })}
    </div>
  );
}

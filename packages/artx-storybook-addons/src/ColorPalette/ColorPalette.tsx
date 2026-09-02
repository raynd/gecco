import { computeWcag, textOnBackground } from '../wcag.js';
import styles from './ColorPalette.module.css';
import type { ColorPaletteManifest, ColorPaletteManifestToken } from './types.js';

interface ColorPaletteProps {
  manifest: ColorPaletteManifest;
}

const PALETTE_ORDER = ['ink', 'gold', 'neutral', 'semantic'];

function WcagBadge({ passes, label }: { passes: boolean; label: string }) {
  return (
    <span className={passes ? styles.badgePass : styles.badgeFail}>
      {label} {passes ? '✓' : '✗'}
    </span>
  );
}

function ColorSwatch({ hex, shade, cssVar }: { hex: string; shade: string; cssVar: string }) {
  const wcag = computeWcag(hex);
  const textColor = textOnBackground(hex);

  return (
    <div className={styles.swatch}>
      <div className={styles.swatchColor} style={{ background: hex }} title={`${shade}: ${hex}`}>
        <span
          className={styles.swatchHex}
          style={{ color: textColor === 'white' ? '#ffffff' : '#0a0a14' }}
        >
          {shade}
        </span>
      </div>
      <div className={styles.swatchMeta}>
        <code className={styles.swatchHexVal}>{hex}</code>
        <code className={styles.swatchVar}>{cssVar}</code>
        {wcag && (
          <div className={styles.wcagRow}>
            <span className={styles.wcagContrast} title="Contrast on white">
              {wcag.contrastOnWhite.toFixed(1)}:1
            </span>
            <WcagBadge passes={wcag.aaNormalOnWhite} label="AA" />
            <WcagBadge passes={wcag.aaaNormalOnWhite} label="AAA" />
          </div>
        )}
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
      return { shade, hex: val?.value ?? '', cssVar: prop.cssVar ?? '' };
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
 * hand-authored DTCG example (whose tokens sit in one "colors" group named
 * ink/gold/neutral/semantic) — Figma-inbound manifests group tokens by
 * component/context instead (e.g. "button", "card", "color"), so this must
 * not assume a fixed group name or a closed set of token names, otherwise
 * entire manifests silently render nothing (as happened for the Figma
 * example, whose manifest has no group literally named "colors").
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
  // Only qualify each section heading with its manifest group name when
  // there's more than one group to disambiguate — the common case (a
  // single "colors" group, as in the DTCG/modular-scale examples) stays
  // clean, while Figma-inbound manifests (multiple groups, occasionally
  // with same-named tokens across groups, e.g. "danger" in both "button"
  // and "color") remain unambiguous.
  const hasMultipleGroups = new Set(orderedTokens.map((entry) => entry.groupName)).size > 1;

  return (
    <div className={styles.root}>
      {/* Header */}
      <div className={styles.header}>
        <h1 className={styles.title}>Color Palette</h1>
        <div className={styles.meta}>
          <span className={styles.badge}>{orderedTokens.length} scales</span>
          <span className={styles.badge}>WCAG 2.1</span>
          <span className={styles.badge}>artx {manifest.artxVersion}</span>
        </div>
      </div>

      {/* Palette groups — one section per token, across all manifest groups */}
      {orderedTokens.map(({ groupName, token }) => {
        const shades = extractShades(token);
        if (shades.length === 0) return null;
        return (
          <div key={`${groupName}/${token.name}`} className={styles.group}>
            <div className={styles.groupHeader}>
              <span className={styles.groupName}>
                {hasMultipleGroups ? `${groupName} · ${token.name}` : token.name}
              </span>
              <span className={styles.groupCount}>{shades.length} shades</span>
            </div>
            <div className={styles.swatches}>
              {shades.map(({ shade, hex, cssVar }) => (
                <ColorSwatch key={shade} shade={shade} hex={hex} cssVar={cssVar} />
              ))}
            </div>
          </div>
        );
      })}

      {/* WCAG legend */}
      <div className={styles.legend}>
        <span className={styles.legendTitle}>Contrast ratios against white background</span>
        <span className={styles.legendItem}>
          <WcagBadge passes={true} label="AA" /> ≥ 4.5:1 normal text
        </span>
        <span className={styles.legendItem}>
          <WcagBadge passes={true} label="AAA" /> ≥ 7.0:1 enhanced
        </span>
      </div>
    </div>
  );
}

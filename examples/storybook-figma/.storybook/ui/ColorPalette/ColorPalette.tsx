import { computeWcag, textOnBackground } from "@/utils/wcag";
import type { ColorPaletteManifest, ColorPaletteManifestToken } from "./types";
import styles from "./ColorPalette.module.css";

interface ColorPaletteProps {
  manifest: ColorPaletteManifest;
}

const PALETTE_ORDER = ["ink", "gold", "neutral", "semantic"];

function WcagBadge({ passes, label }: { passes: boolean; label: string }) {
  return (
    <span className={passes ? styles.badgePass : styles.badgeFail}>
      {label} {passes ? "✓" : "✗"}
    </span>
  );
}

function ColorSwatch({
  hex,
  shade,
  cssVar,
}: {
  hex: string;
  shade: string;
  cssVar: string;
}) {
  const wcag = computeWcag(hex);
  const textColor = textOnBackground(hex);

  return (
    <div className={styles.swatch}>
      <div
        className={styles.swatchColor}
        style={{ background: hex }}
        title={`${shade}: ${hex}`}
      >
        <span
          className={styles.swatchHex}
          style={{ color: textColor === "white" ? "#ffffff" : "#0a0a14" }}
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
      const val =
        prop.values["static"] ??
        prop.values["light"] ??
        Object.values(prop.values)[0];
      return { shade, hex: val?.value ?? "", cssVar: prop.cssVar ?? "" };
    })
    .filter((s) => s.hex.startsWith("#"))
    .sort((a, b) => {
      const na = Number(a.shade);
      const nb = Number(b.shade);
      if (!isNaN(na) && !isNaN(nb)) return na - nb;
      return a.shade.localeCompare(b.shade);
    });
}

export function ColorPalette({ manifest }: ColorPaletteProps) {
  // Get tokens from the colors group, sorted by PALETTE_ORDER
  const colorsGroup = manifest.groups.find((g) => g.name === "colors");
  if (!colorsGroup) return null;

  const tokens = [...colorsGroup.tokens].sort((a, b) => {
    const ai = PALETTE_ORDER.indexOf(a.name);
    const bi = PALETTE_ORDER.indexOf(b.name);
    if (ai === -1 && bi === -1) return a.name.localeCompare(b.name);
    if (ai === -1) return 1;
    if (bi === -1) return -1;
    return ai - bi;
  });

  return (
    <div className={styles.root}>
      {/* Header */}
      <div className={styles.header}>
        <h1 className={styles.title}>Color Palette</h1>
        <div className={styles.meta}>
          <span className={styles.badge}>{tokens.length} scales</span>
          <span className={styles.badge}>WCAG 2.1</span>
          <span className={styles.badge}>artx {manifest.artxVersion}</span>
        </div>
      </div>

      {/* Palette groups */}
      {tokens.map((token) => {
        const shades = extractShades(token);
        return (
          <div key={token.name} className={styles.group}>
            <div className={styles.groupHeader}>
              <span className={styles.groupName}>{token.name}</span>
              <span className={styles.groupCount}>{shades.length} shades</span>
            </div>
            <div className={styles.swatches}>
              {shades.map(({ shade, hex, cssVar }) => (
                <ColorSwatch
                  key={shade}
                  shade={shade}
                  hex={hex}
                  cssVar={cssVar}
                />
              ))}
            </div>
          </div>
        );
      })}

      {/* WCAG legend */}
      <div className={styles.legend}>
        <span className={styles.legendTitle}>
          Contrast ratios against white background
        </span>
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

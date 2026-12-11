import { useId } from 'react';
import '../sb-variables.css';
import styles from './ColorPalette.module.css';
import { getOrderedShades, getOrderedTokens } from './helpers.js';
import { ColorSwatch } from './SubComponents/ColorSwatch.js';
import type { ColorPaletteManifest } from './types.js';

interface ColorPaletteProps {
  manifest: ColorPaletteManifest;
}

export function ColorPalette({ manifest }: ColorPaletteProps) {
  const idPrefix = useId();
  const tokens = getOrderedTokens(manifest);
  const hasMultipleGroups = new Set(tokens.map(({ groupName }) => groupName)).size > 1;

  return (
    <div className={`sb-container ${styles.palette}`}>
      <div className={`sb-header ${styles.header}`}>
        <h1 className="sb-h1">Color palette</h1>
      </div>

      {tokens.map(({ groupName, token }, index) => {
        const shades = getOrderedShades(token);
        if (shades.length === 0) return null;

        const heading = hasMultipleGroups ? `${groupName} · ${token.name}` : token.name;
        const headingId = `${idPrefix}-group-${index}`;

        return (
          <section
            key={`${groupName}/${token.name}`}
            className={styles.group}
            aria-labelledby={headingId}
          >
            <header className={styles.groupHeader}>
              <h2 id={headingId} className={styles.groupName}>
                {heading}
              </h2>
              <p className={styles.shadeCount}>
                {shades.length} {shades.length === 1 ? 'shade' : 'shades'}
              </p>
            </header>

            <ul className={styles.swatchList}>
              {shades.map((shade) => (
                <ColorSwatch key={shade.name} shade={shade} />
              ))}
            </ul>
          </section>
        );
      })}
    </div>
  );
}

import type { ColorPaletteShade } from '../types.js';
import styles from './ColorSwatch.module.css';

interface ColorSwatchProps {
  shade: ColorPaletteShade;
}

export function ColorSwatch({ shade }: ColorSwatchProps) {
  return (
    <li className={styles.swatch}>
      <figure className={styles.sample}>
        <div className={styles.color} style={{ backgroundColor: shade.value }} aria-hidden="true" />
        <figcaption className={styles.shadeName}>{shade.name}</figcaption>
      </figure>

      <dl className={styles.definitions}>
        <div className={styles.definition}>
          <dt>Hex</dt>
          <dd>
            <code>{shade.value}</code>
          </dd>
        </div>
        {shade.cssVar && (
          <div className={styles.definition}>
            <dt>CSS custom property</dt>
            <dd>
              <code>{shade.cssVar}</code>
            </dd>
          </div>
        )}
      </dl>
    </li>
  );
}

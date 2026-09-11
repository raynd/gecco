import '../sb-variables.css';
import styles from './SpacingSpecimen.module.css';
import type { SpacingSpecimenManifest, SpacingSpecimenManifestToken } from './types.js';

interface SpacingSpecimenProps {
  manifest: SpacingSpecimenManifest;
  showSpecValues?: boolean;
}

interface SpacingValue {
  vp: string;
  value: string;
  px?: string;
  isStatic: boolean;
}

interface SpecimenRowModel {
  key: string;
  label: string;
  cssVar?: string;
  values: SpacingValue[];
  sortPx: number;
}

/**
 * Resolve every viewport (or static) value for a single token property, in
 * configured viewport order — falling back to definition order for unknown
 * viewport keys so unfamiliar manifests still render something useful.
 */
function getPropertyValues(
  values: Record<string, { value: string; px?: string }>,
  orderedViewports: string[],
): SpacingValue[] {
  const keys = Object.keys(values);
  if (keys.length === 1 && keys[0] === 'static') {
    const s = values.static;
    return [{ vp: 'value', value: s.value, px: s.px, isStatic: true }];
  }

  const ordered = orderedViewports
    .filter((vp) => values[vp])
    .map((vp) => ({
      vp,
      value: values[vp].value,
      px: values[vp].px,
      isStatic: false,
    }));
  if (ordered.length > 0) return ordered;

  // Unrecognized viewport keys — fall back to definition order.
  return keys.map((vp) => ({
    vp,
    value: values[vp].value,
    px: values[vp].px,
    isStatic: false,
  }));
}

/**
 * Numeric size of a row at the *last* configured viewport — the widest one.
 *
 * `px` is the pre-resolved absolute value and is preferred; the raw `value`
 * (e.g. `2.5rem`) is only parsed as a fallback, with `rem`/`em` scaled by the
 * 16px root default so all rows stay comparable on one numeric axis.
 */
function largestViewportPx(values: SpacingValue[]): number {
  const last = values[values.length - 1];
  if (!last) return Number.NEGATIVE_INFINITY;

  const parsed = Number.parseFloat(last.px ?? last.value);
  if (!Number.isFinite(parsed)) return Number.NEGATIVE_INFINITY;

  const isRelative = !last.px && /r?em\s*$/.test(last.value);
  return isRelative ? parsed * 16 : parsed;
}

/**
 * Every property on a token is a distinct generated CSS variable (e.g. a
 * `border` token can have `default`/`large`/`small`/`tiny` variants) — each
 * gets its own specimen row so no value is silently dropped.
 */
function buildTokenRows(
  token: SpacingSpecimenManifestToken,
  orderedViewports: string[],
): SpecimenRowModel[] {
  const propertyEntries = Object.entries(token.properties);
  const isSingleValueProperty = propertyEntries.length === 1 && propertyEntries[0][0] === 'value';

  return propertyEntries.map(([propName, prop]) => {
    const values = getPropertyValues(prop.values, orderedViewports);
    return {
      key: `${token.name}.${propName}`,
      label: isSingleValueProperty ? token.name : `${token.name} · ${propName}`,
      cssVar: prop.cssVar ?? token.cssVar,
      values,
      sortPx: largestViewportPx(values),
    };
  });
}

export function SpacingSpecimen({ manifest, showSpecValues = true }: SpacingSpecimenProps) {
  const orderedViewports =
    manifest.viewports?.map((v) => v.name) ??
    manifest.groups
      .flatMap((g) => g.tokens)
      .flatMap((t) => Object.values(t.properties))
      .flatMap((p) => Object.keys(p.values))
      .filter((vp, idx, arr) => vp !== 'static' && arr.indexOf(vp) === idx);

  const groups = manifest.groups.map((group) => ({
    name: group.name,
    rows: group.tokens
      .flatMap((token) => buildTokenRows(token, orderedViewports))
      .sort((a, b) => b.sortPx - a.sortPx),
  }));
  const hasMultipleGroups = groups.length > 1;
  const allRows = groups.flatMap((g) => g.rows);
  const hasResponsive = allRows.some((row) => row.values.length > 0 && !row.values[0].isStatic);

  return (
    <div className="sb-container">
      {showSpecValues && (
        <header className="sb-header">
          <h1 className="sb-h3">Spacing Scale</h1>
          <div className="sb-meta">
            {hasResponsive && <span className="sb-badge">responsive</span>}
            <span className="sb-badge">{allRows.length} values</span>
          </div>
        </header>
      )}

      {groups.map((group) => (
        <div key={group.name} className="sb-group">
          {showSpecValues && hasMultipleGroups && <div className="sb-group-name">{group.name}</div>}

          {group.rows.map((row) => (
            <div key={row.key} className={styles.row}>
              {/* Left: visual specimen — sized by the real generated CSS variable */}
              <div className={styles.specimen}>
                <span
                  className={styles.specimenBox}
                  style={row.cssVar ? { width: `min(var(${row.cssVar}), 100%)` } : undefined}
                />
              </div>

              {/* Right: described values across all viewports */}
              {showSpecValues && (
                <div className="sb-responsive-grid">
                  <div className={styles.specimenMeta}>
                    <span className={styles.stepName}>{row.label}</span>
                    {row.cssVar && <code className={styles.stepVar}>{row.cssVar}</code>}
                  </div>
                  <div className="sb-legend">
                    {row.values[0]?.isStatic ? 'value' : 'value across viewports'}
                  </div>
                  <div className="sb-specimen-grid">
                    {row.values.map(({ vp, value }) => (
                      <div key={vp} className="sb-cell">
                        <span>{vp}</span>
                        <span className="sb-legend-value">{value}</span>
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </div>
          ))}
        </div>
      ))}

      {showSpecValues && (
        <footer className="sb-footer">
          <span className="sb-footer-note">All values generated by artx</span>
        </footer>
      )}
    </div>
  );
}

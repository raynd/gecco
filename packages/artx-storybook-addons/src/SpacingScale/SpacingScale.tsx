import styles from './SpacingScale.module.css';
import type { SpacingScaleManifest, SpacingScaleManifestToken } from './types.js';

interface SpacingScaleProps {
  manifest: SpacingScaleManifest;
}

/**
 * Get all viewport values for the first property of a token in configured order.
 * Returns `[{ vp, value, px }]` — or a single "static" entry if non-responsive.
 */
function getValues(
  token: SpacingScaleManifestToken,
  orderedViewports: string[],
): Array<{ vp: string; value: string; px?: string; isStatic: boolean }> {
  for (const prop of Object.values(token.properties)) {
    const keys = Object.keys(prop.values);
    if (keys.length === 1 && keys[0] === 'static') {
      const s = prop.values.static;
      return [{ vp: 'static', value: s.value, px: s.px, isStatic: true }];
    }
    // Responsive — return in configured viewport order
    const ordered = orderedViewports
      .filter((vp) => prop.values[vp])
      .map((vp) => ({
        vp,
        value: prop.values[vp].value,
        px: prop.values[vp].px,
        isStatic: false,
      }));
    if (ordered.length > 0) return ordered;
    // Unknown keys — return all in definition order
    return keys.map((vp) => ({
      vp,
      value: prop.values[vp].value,
      px: prop.values[vp].px,
      isStatic: false,
    }));
  }
  return [];
}

/** Reference px value for sorting — prefer vpm, fallback to first available. */
function refPx(token: SpacingScaleManifestToken, referenceViewport?: string): number {
  for (const prop of Object.values(token.properties)) {
    const ref =
      (referenceViewport ? prop.values[referenceViewport] : undefined) ??
      prop.values.static ??
      Object.values(prop.values)[0];
    if (ref?.px) return parseFloat(ref.px);
  }
  return 0;
}

function sortByPx(
  tokens: SpacingScaleManifestToken[],
  referenceViewport?: string,
): SpacingScaleManifestToken[] {
  return [...tokens].sort((a, b) => refPx(a, referenceViewport) - refPx(b, referenceViewport));
}

export function SpacingScale({ manifest }: SpacingScaleProps) {
  const manifestViewportOrder =
    manifest.viewports?.map((v) => v.name) ??
    manifest.groups
      .flatMap((g) => g.tokens)
      .flatMap((t) => Object.values(t.properties))
      .flatMap((p) => Object.keys(p.values))
      .filter((vp, idx, arr) => vp !== 'static' && arr.indexOf(vp) === idx);
  const referenceViewport = manifestViewportOrder.includes('vpm')
    ? 'vpm'
    : manifestViewportOrder[0];
  const groups = manifest.groups.map((group) => ({
    name: group.name,
    tokens: sortByPx(group.tokens, referenceViewport),
  }));
  const allTokens = groups.flatMap((group) =>
    group.tokens.map((token) => ({ groupName: group.name, token })),
  );
  const hasMultipleGroups = groups.length > 1;
  const maxPxByGroup = new Map(
    groups.map((group) => [
      group.name,
      group.tokens.reduce((max, token) => Math.max(max, refPx(token, referenceViewport)), 0),
    ]),
  );

  const hasResponsive = allTokens.some(({ token }) => {
    const vals = getValues(token, manifestViewportOrder);
    return vals.length > 0 && !vals[0].isStatic;
  });

  return (
    <div className={styles.root}>
      <div className={styles.header}>
        <h1 className={styles.title}>Spacing Scale</h1>
        <div className={styles.meta}>
          {hasResponsive && <span className={styles.badge}>responsive</span>}
          <span className={styles.badge}>{allTokens.length} steps</span>
          <span className={styles.badge}>artx {manifest.artxVersion}</span>
        </div>
      </div>

      {hasResponsive ? (
        /* ── Responsive layout ── */
        <div className={styles.responsiveList}>
          {allTokens.map(({ groupName, token }) => {
            const vals = getValues(token, manifestViewportOrder);
            const ref = referenceViewport
              ? (vals.find((v) => v.vp === referenceViewport) ?? vals[0])
              : vals[0];
            const maxPx = maxPxByGroup.get(groupName) ?? 0;
            const barWidth = maxPx > 0 ? (refPx(token, referenceViewport) / maxPx) * 100 : 0;

            return (
              <div key={`${groupName}.${token.name}`} className={styles.responsiveRow}>
                <div className={styles.responsiveMeta}>
                  <code className={styles.stepNum}>
                    {hasMultipleGroups ? `${groupName} / ${token.name}` : token.name}
                  </code>
                  <code className={styles.varName}>{token.cssVar}</code>
                </div>

                <div className={styles.vpGrid}>
                  {vals.map(({ vp, value, px }) => (
                    <div
                      key={vp}
                      className={`${styles.vpCell} ${vp === referenceViewport ? styles.vpCellRef : ''}`}
                    >
                      <span className={styles.vpName}>{vp}</span>
                      <span className={styles.vpValue}>{value}</span>
                      {px && <span className={styles.vpPx}>{px}</span>}
                    </div>
                  ))}
                </div>

                <div className={styles.barWrap}>
                  <span
                    className={styles.bar}
                    style={{ width: `${barWidth}%` }}
                    title={`ref: ${ref?.value} · ${ref?.px}`}
                  />
                </div>
              </div>
            );
          })}
        </div>
      ) : (
        /* ── Static layout ── */
        <div className={styles.table}>
          <div className={styles.tableHead}>
            <span className={styles.colStep}>step</span>
            <span className={styles.colRem}>rem</span>
            <span className={styles.colPx}>px</span>
            <span className={styles.colVar}>css variable</span>
            <span className={styles.colBar}>visual</span>
          </div>

          {allTokens.map(({ groupName, token }) => {
            const vals = getValues(token, manifestViewportOrder);
            const sv = vals[0];
            const maxPx = maxPxByGroup.get(groupName) ?? 0;
            const barWidth = maxPx > 0 ? (refPx(token, referenceViewport) / maxPx) * 100 : 0;

            return (
              <div key={`${groupName}.${token.name}`} className={styles.row}>
                <span className={styles.colStep}>
                  <code className={styles.stepNum}>
                    {hasMultipleGroups ? `${groupName} / ${token.name}` : token.name}
                  </code>
                </span>
                <span className={styles.colRem}>
                  <code>{sv?.value ?? '—'}</code>
                </span>
                <span className={styles.colPx}>
                  <code className={styles.pxValue}>{sv?.px ?? '—'}</code>
                </span>
                <span className={styles.colVar}>
                  <code className={styles.varName}>{token.cssVar}</code>
                </span>
                <span className={styles.colBar}>
                  <span
                    className={styles.bar}
                    style={{ width: `${barWidth}%` }}
                    title={`${sv?.px} · ${sv?.value}`}
                  />
                </span>
              </div>
            );
          })}
        </div>
      )}

      <div className={styles.footer}>
        <span className={styles.footerNote}>
          All values generated by artx · {manifest.generatedAt.slice(0, 10)}
        </span>
      </div>
    </div>
  );
}

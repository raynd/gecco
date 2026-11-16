import clsx from 'clsx';
import { useId } from 'react';
import '../sb-variables.css';
import { useCurrentViewportName } from '../CurrentViewport/CurrentViewportProvider.js';
import type { SpacingScaleValue } from './helpers.js';
import { getOrderedViewports, getTokenValues, sortTokensByReference } from './helpers.js';
import styles from './SpacingScale.module.css';
import type { SpacingScaleManifest } from './types.js';

interface SpacingScaleProps {
  manifest: SpacingScaleManifest;
}

function ValueContent({ value }: { value?: SpacingScaleValue }) {
  if (!value) return <span className={styles.emptyValue}>—</span>;

  return (
    <>
      <code className={styles.value}>{value.value}</code>
      {value.px && <span className={styles.pixelValue}>{value.px}</span>}
    </>
  );
}

function Preview({ cssVar }: { cssVar?: string }) {
  const width = cssVar ? `var(${cssVar}, 0px)` : '0px';

  return (
    <div
      className={styles.previewTrack}
      style={{ width: `max(7rem, ${width})` }}
      aria-hidden="true"
    >
      <span className={styles.previewBar} style={{ width }} />
    </div>
  );
}

export function SpacingScale({ manifest }: SpacingScaleProps) {
  const idPrefix = useId();
  const currentViewport = useCurrentViewportName();
  const viewports = getOrderedViewports(manifest);
  const referenceViewport = viewports.includes('vpm') ? 'vpm' : viewports[0];
  const groups = manifest.groups.map(({ name, tokens }) => ({
    name,
    tokens: sortTokensByReference(
      tokens.filter((token) => getTokenValues(token, viewports).length > 0),
      referenceViewport,
    ),
  }));
  const allTokens = groups.flatMap((group) => group.tokens);
  const hasResponsive = allTokens.some((token) => !getTokenValues(token, viewports)[0]?.isStatic);

  return (
    <div className={`sb-container ${styles.root}`}>
      <div className="sb-header">
        <h1 className="sb-h3">Spacing Scale</h1>
        <div className="sb-meta">
          {hasResponsive && <span className="sb-badge">responsive</span>}
          <span className="sb-badge">{allTokens.length} steps</span>
          {hasResponsive && <span className="sb-badge">{viewports.length} viewports</span>}
          <span className="sb-badge">artx {manifest.artxVersion}</span>
        </div>
      </div>

      {groups.map((group, index) => {
        if (group.tokens.length === 0) return null;

        const headingId = `${idPrefix}-group-${index}`;

        return (
          <section key={group.name} className={styles.group} aria-labelledby={headingId}>
            <header className={styles.groupHeader}>
              <h2 id={headingId} className={styles.groupTitle}>
                {group.name}
              </h2>
              <span className={styles.groupCount}>
                {group.tokens.length} {group.tokens.length === 1 ? 'step' : 'steps'}
              </span>
            </header>

            <div className={styles.tableWrap}>
              <table className={styles.table}>
                <caption className={styles.srOnly}>{group.name} spacing values</caption>
                <thead>
                  <tr>
                    <th scope="col">Step</th>
                    <th scope="col">CSS custom property</th>
                    <th scope="col">Preview</th>
                    {hasResponsive ? (
                      viewports.map((viewport) => (
                        <th
                          key={viewport}
                          scope="col"
                          className={
                            viewport === currentViewport ? styles.currentViewport : undefined
                          }
                          aria-current={viewport === currentViewport ? 'true' : undefined}
                        >
                          <span>{viewport}</span>
                          {manifest.viewports?.find((item) => item.name === viewport)?.minWidth && (
                            <span className={styles.viewportWidth}>
                              {manifest.viewports.find((item) => item.name === viewport)?.minWidth}
                            </span>
                          )}
                        </th>
                      ))
                    ) : (
                      <th scope="col">Value</th>
                    )}
                  </tr>
                </thead>
                <tbody>
                  {group.tokens.map((token) => {
                    const values = getTokenValues(token, viewports);
                    const referenceValue =
                      values.find(({ viewport }) => viewport === referenceViewport) ??
                      values.find(({ isStatic }) => isStatic) ??
                      values[0];

                    return (
                      <tr key={token.name}>
                        <th scope="row">
                          <span className={styles.tokenName}>{token.name}</span>
                        </th>
                        <td className={styles.variableCell}>
                          {token.cssVar ? (
                            <code className={styles.variableName}>{token.cssVar}</code>
                          ) : (
                            <span className={styles.emptyValue}>—</span>
                          )}
                        </td>
                        <td>
                          <Preview cssVar={token.cssVar} />
                        </td>
                        {hasResponsive ? (
                          values[0]?.isStatic ? (
                            <td
                              colSpan={Math.max(viewports.length, 1)}
                              className={styles.staticCell}
                            >
                              <ValueContent value={referenceValue} />
                              <span className={styles.staticNote}>same at every viewport</span>
                            </td>
                          ) : (
                            viewports.map((viewport) => (
                              <td
                                key={viewport}
                                className={clsx(
                                  styles.valueCell,
                                  viewport === currentViewport && styles.currentViewport,
                                )}
                              >
                                <ValueContent
                                  value={values.find((item) => item.viewport === viewport)}
                                />
                              </td>
                            ))
                          )
                        ) : (
                          <td className={styles.valueCell}>
                            <ValueContent value={referenceValue} />
                          </td>
                        )}
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            </div>
          </section>
        );
      })}

      <div className="sb-footer">
        <span className="sb-footer-note">
          Generated by artx · {manifest.generatedAt.slice(0, 10)}
        </span>
      </div>
    </div>
  );
}

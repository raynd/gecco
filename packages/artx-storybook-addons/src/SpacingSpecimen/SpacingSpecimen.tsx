import clsx from 'clsx';
import { useId } from 'react';
import '../sb-variables.css';
import { useCurrentViewportName } from '../CurrentViewport/CurrentViewportProvider.js';
import type { SpacingValue, SpecimenRowModel } from './helpers.js';
import { buildTokenRows, getOrderedViewports, sortRowsByReference } from './helpers.js';
import styles from './SpacingSpecimen.module.css';
import type { SpacingSpecimenManifest } from './types.js';

interface SpacingSpecimenProps {
  manifest: SpacingSpecimenManifest;
  showSpecValues?: boolean;
}

function ValueContent({ value }: { value?: SpacingValue }) {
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

function isStaticRow(row: SpecimenRowModel): boolean {
  return row.values.length === 1 && row.values[0].isStatic;
}

export function SpacingSpecimen({ manifest, showSpecValues = true }: SpacingSpecimenProps) {
  const idPrefix = useId();
  const currentViewport = useCurrentViewportName();
  const viewports = getOrderedViewports(manifest);
  const referenceViewport = viewports.includes('vpm') ? 'vpm' : viewports[0];
  const groups = manifest.groups.map(({ name, tokens }) => ({
    name,
    rows: sortRowsByReference(
      tokens.flatMap((token) => buildTokenRows(token, viewports)),
      referenceViewport,
    ),
  }));
  const allRows = groups.flatMap((group) => group.rows);
  const hasResponsive = allRows.some((row) => row.values.some(({ isStatic }) => !isStatic));

  return (
    <div className={`sb-container ${styles.root}`}>
      <div className="sb-header">
        <h1 className="sb-h3">Spacing Scale</h1>
        {showSpecValues && (
          <div className="sb-meta">
            {hasResponsive && <span className="sb-badge">responsive</span>}
            <span className="sb-badge">{allRows.length} values</span>
            {hasResponsive && <span className="sb-badge">{viewports.length} viewports</span>}
            <span className="sb-badge">artx {manifest.artxVersion}</span>
          </div>
        )}
      </div>

      {groups.map((group, index) => {
        if (group.rows.length === 0) return null;

        const headingId = `${idPrefix}-group-${index}`;

        return (
          <section key={group.name} className={styles.group} aria-labelledby={headingId}>
            <h2 id={headingId} className={styles.groupTitle}>
              {group.name}
            </h2>

            {showSpecValues ? (
              <div className={styles.tableWrap}>
                <table className={styles.table}>
                  <caption className={styles.srOnly}>{group.name} spacing values</caption>
                  <thead>
                    <tr>
                      <th scope="col">Spacing token</th>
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
                            {manifest.viewports?.find((item) => item.name === viewport)
                              ?.minWidth && (
                              <span className={styles.viewportWidth}>
                                {
                                  manifest.viewports.find((item) => item.name === viewport)
                                    ?.minWidth
                                }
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
                    {group.rows.map((row) => (
                      <tr key={row.key}>
                        <th scope="row">{row.label}</th>
                        <td className={styles.variableCell}>
                          {row.cssVar ? (
                            <code className={styles.variableName}>{row.cssVar}</code>
                          ) : (
                            <span className={styles.emptyValue}>—</span>
                          )}
                        </td>
                        <td>
                          <Preview cssVar={row.cssVar} />
                        </td>
                        {hasResponsive ? (
                          isStaticRow(row) ? (
                            <td
                              colSpan={Math.max(viewports.length, 1)}
                              className={styles.staticCell}
                            >
                              <ValueContent value={row.values[0]} />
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
                                  value={row.values.find((item) => item.viewport === viewport)}
                                />
                              </td>
                            ))
                          )
                        ) : (
                          <td className={styles.valueCell}>
                            <ValueContent value={row.values[0]} />
                          </td>
                        )}
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            ) : (
              <ul className={styles.visualList}>
                {group.rows.map((row) => (
                  <li key={row.key} className={styles.visualRow}>
                    <figure className={styles.visualFigure}>
                      <figcaption className={styles.visualLabel}>{row.label}</figcaption>
                      <Preview cssVar={row.cssVar} />
                    </figure>
                  </li>
                ))}
              </ul>
            )}
          </section>
        );
      })}

      {showSpecValues && (
        <div className="sb-footer">
          <span className="sb-footer-note">
            Generated by artx · {manifest.generatedAt.slice(0, 10)}
          </span>
        </div>
      )}
    </div>
  );
}

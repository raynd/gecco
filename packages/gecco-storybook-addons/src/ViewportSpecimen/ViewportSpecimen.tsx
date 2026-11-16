import '../sb-variables.css';
import { useCurrentViewport } from '../CurrentViewport/CurrentViewportProvider.js';
import type { ViewportSpecimenManifest } from './types.js';
import styles from './ViewportSpecimen.module.css';

interface ViewportSpecimenProps {
  manifest: ViewportSpecimenManifest;
}

export function ViewportSpecimen({ manifest }: ViewportSpecimenProps) {
  const currentViewport = useCurrentViewport();
  const { viewports } = manifest;

  return (
    <div className={`sb-container ${styles.root}`}>
      <div className="sb-header">
        <h1 className="sb-h3">Viewports</h1>
        <div className="sb-meta">
          <span className="sb-badge">{viewports.length} viewports</span>
          {currentViewport?.name && (
            <span className="sb-badge">current: {currentViewport.name}</span>
          )}
          {currentViewport && currentViewport.width > 0 && (
            <span className="sb-badge">
              preview: {currentViewport.width} x {currentViewport.height} px
            </span>
          )}
        </div>
      </div>

      <p className={styles.description}>
        One shared contract for responsive typography, spacing and layout. Resize the preview to
        follow the active viewport.
      </p>

      {viewports.length === 0 ? (
        <p className={styles.description}>No viewports defined in this manifest.</p>
      ) : (
        <div className={styles.tableWrap}>
          <table className={styles.table}>
            <caption className={styles.srOnly}>
              Viewport minimum widths and responsive ranges. Each range includes its minimum width
              and excludes the next viewport's minimum.
            </caption>
            <thead>
              <tr>
                <th scope="col">Viewport</th>
                <th scope="col">Minimum width</th>
                <th scope="col">Width range</th>
                <th scope="col">CSS activation</th>
              </tr>
            </thead>
            <tbody>
              {viewports.map((viewport, index) => {
                const nextViewport = viewports[index + 1];
                const isCurrent = viewport.name === currentViewport?.name;

                return (
                  <tr
                    key={viewport.name}
                    className={isCurrent ? styles.currentViewport : undefined}
                    aria-current={isCurrent ? 'true' : undefined}
                  >
                    <th scope="row">
                      <span className={styles.viewportName}>
                        <code>{viewport.name}</code>
                        {index === 0 && <span className="sb-badge">base</span>}
                        {isCurrent && <span className="sb-badge">current</span>}
                      </span>
                    </th>
                    <td>
                      <code>{viewport.minWidth}</code>
                    </td>
                    <td className={styles.range}>
                      <code>{viewport.minWidth}</code>
                      {nextViewport ? (
                        <>
                          {' to < '}
                          <code>{nextViewport.minWidth}</code>
                        </>
                      ) : (
                        ' and up'
                      )}
                    </td>
                    <td>
                      <code className={styles.query}>
                        {index === 0
                          ? ':root (no media query)'
                          : `@media (min-width: ${viewport.minWidth})`}
                      </code>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}

      <p className={styles.note}>
        Minimum widths are inclusive. Values carry forward until the next viewport overrides them;
        the last range has no upper limit.
      </p>
      <div className="sb-footer">
        <span className="sb-footer-note">
          Generated &middot; {manifest.generatedAt.slice(0, 10)}
        </span>
      </div>
    </div>
  );
}

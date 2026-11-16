import '../sb-variables.css';

import clsx from 'clsx';
import { useCurrentViewportName } from '../CurrentViewport/CurrentViewportProvider.js';
import styles from './TypeSpecimen.module.css';
import type { TypeSpecimenManifest, TypeSpecimenManifestToken } from './types.js';

interface TypeSpecimenProps {
  manifest: TypeSpecimenManifest;
  showSpecValues?: boolean;
  enableTextBoxTrim?: boolean;
}

const SPECIMEN_TEXT = 'The quick brown fox jumps over the lazy dog';

interface FontSizeValue {
  vp: string;
  fontSize: string;
  px?: string;
  lineHeight: string;
}

interface TokenRowModel {
  token: TypeSpecimenManifestToken;
  cssVar: string;
  sampleText: string;
  viewportMetrics: FontSizeValue[];
}

function formatScaleName(scaleName?: string): string {
  if (!scaleName) return 'Custom';
  return scaleName
    .split('-')
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(' ');
}

function getFontSizeValues(
  token: TypeSpecimenManifestToken,
  orderedViewports: string[],
): FontSizeValue[] {
  const fontSizeProp = token.properties['font-size'];
  const lineHeightProp = token.properties['line-height'];
  if (!fontSizeProp) return [];

  return orderedViewports
    .filter((vp) => fontSizeProp.values[vp])
    .map((vp) => ({
      vp,
      fontSize: fontSizeProp.values[vp].value,
      px: fontSizeProp.values[vp].px,
      lineHeight: lineHeightProp?.values[vp]?.value ?? '—',
    }));
}

/**
 * Numeric size of a token at the *last* configured viewport — the widest one.
 *
 * `px` is the pre-resolved absolute value and is preferred; the raw `value`
 * (e.g. `2.5rem`) is only parsed as a fallback, with `rem`/`em` scaled by the
 * 16px root default so all tokens stay comparable on one numeric axis.
 */
function largestViewportPx(token: TypeSpecimenManifestToken, orderedViewports: string[]): number {
  const values = getFontSizeValues(token, orderedViewports);
  const last = values[values.length - 1];
  if (!last) return Number.NEGATIVE_INFINITY;

  const parsed = Number.parseFloat(last.px ?? last.fontSize);
  if (!Number.isFinite(parsed)) return Number.NEGATIVE_INFINITY;

  const isRelative = !last.px && /r?em\s*$/.test(last.fontSize);
  return isRelative ? parsed * 16 : parsed;
}

/**
 * Orders every token in the manifest from the largest type size down to the
 * smallest, ranked by its size at the widest viewport.
 *
 * Ranking on the real generated values (rather than a hardcoded name list)
 * keeps the specimen correct for any inbound source — token names differ per
 * source and carry no inherent order.
 */
function getOrderedTokens(
  manifest: TypeSpecimenManifest,
  orderedViewports: string[],
): TypeSpecimenManifestToken[] {
  return manifest.groups
    .flatMap((group) => group.tokens)
    .map((token) => ({ token, px: largestViewportPx(token, orderedViewports) }))
    .sort((a, b) => b.px - a.px)
    .map((entry) => entry.token);
}

class TypeSpecimenViewModelBuilder {
  private readonly orderedViewports: string[];
  private readonly orderedTokens: TypeSpecimenManifestToken[];

  constructor(private readonly manifest: TypeSpecimenManifest) {
    this.orderedViewports = manifest.viewports.map((v) => v.name);
    this.orderedTokens = getOrderedTokens(manifest, this.orderedViewports);
  }

  get tokens(): TypeSpecimenManifestToken[] {
    return this.orderedTokens;
  }

  get scaleHeading(): string {
    return this.manifest.scale
      ? `${formatScaleName(this.manifest.scale.name)} Typography Scale`
      : 'Typography Scale';
  }

  buildRows(): TokenRowModel[] {
    return this.orderedTokens.map((token) => this.buildTokenRow(token));
  }

  private buildTokenRow(token: TypeSpecimenManifestToken): TokenRowModel {
    const fontSizes = getFontSizeValues(token, this.orderedViewports);
    return {
      token,
      cssVar: token.properties['font-size']?.cssVar ?? `--ds-type-${token.name}-font-size`,
      sampleText: SPECIMEN_TEXT,
      viewportMetrics: fontSizes,
    };
  }
}

export function TypeSpecimen({
  manifest,
  showSpecValues = true,
  enableTextBoxTrim = false,
}: TypeSpecimenProps) {
  const viewModel = new TypeSpecimenViewModelBuilder(manifest);
  const currentViewport = useCurrentViewportName();
  const allTokens = viewModel.tokens;
  const rows = viewModel.buildRows();
  const scaleHeading = viewModel.scaleHeading;

  return (
    <div className={clsx('sb-container', enableTextBoxTrim && styles.rootTextBoxTrim)}>
      {showSpecValues && (
        <header className="sb-header">
          <h1 className="sb-h3">{scaleHeading}</h1>
          <div className="sb-meta">
            {manifest.scale && (
              <span className="sb-badge">
                {manifest.scale.name} · φ = {manifest.scale.ratio}
              </span>
            )}
            <span className="sb-badge">{allTokens.length} steps</span>
            <span className="sb-badge">{manifest.viewports.length} viewports</span>
          </div>
        </header>
      )}

      {/* Token rows */}
      {rows.map(({ token, cssVar, sampleText, viewportMetrics }) => (
        <div key={token.name} className={styles.row}>
          {/* Left: specimen text (uses the responsive CSS var directly) */}
          <div className={styles.specimen}>
            <div
              className={styles.specimenText}
              style={{
                fontSize: `var(${cssVar})`,
                lineHeight: `var(--ds-type-${token.name}-line-height)`,
              }}
            >
              {sampleText}
            </div>
          </div>

          {/* Right: responsive font-size values per viewport */}
          {showSpecValues && (
            <div className={styles.responsive}>
              <div className={styles.specimenMeta}>
                <span className={styles.stepName}>{token.name}</span>
                <code className={styles.stepVar}>{cssVar}</code>
              </div>
              <div className={styles.responsiveLabel}>font-size + line-height across viewports</div>
              <div className={styles.vpGrid}>
                {viewportMetrics.map(({ vp, fontSize, px, lineHeight }) => (
                  <div
                    key={vp}
                    className={clsx(
                      styles.vpCell,
                      vp === currentViewport && styles.currentViewport,
                    )}
                  >
                    <span className={styles.vpName}>{vp}</span>
                    <span className={styles.vpValue}>{fontSize}</span>
                    {px && <span className={styles.vpPx}>{px}</span>}
                    <span className={styles.vpLineHeight}>lh {lineHeight}</span>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>
      ))}
    </div>
  );
}

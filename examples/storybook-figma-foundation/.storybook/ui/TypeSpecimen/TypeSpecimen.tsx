import type { TypeSpecimenManifest, TypeSpecimenManifestToken } from "./types";
import styles from "./TypeSpecimen.module.css";

interface TypeSpecimenProps {
  manifest: TypeSpecimenManifest;
  showSpecValues?: boolean;
  enableTextBoxTrim?: boolean;
}

const STEP_ORDER = [
  "h1",
  "h2",
  "h3",
  "subheading",
  "lead",
  "body",
  "caption",
  "overline",
];
const SPECIMEN_TEXT = "The quick brown fox";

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
  if (!scaleName) return "Custom";
  return scaleName
    .split("-")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}

function getFontSizeValues(
  token: TypeSpecimenManifestToken,
  orderedViewports: string[],
): FontSizeValue[] {
  const fontSizeProp = token.properties["font-size"];
  const lineHeightProp = token.properties["line-height"];
  if (!fontSizeProp) return [];

  return orderedViewports
    .filter((vp) => fontSizeProp.values[vp])
    .map((vp) => ({
      vp,
      fontSize: fontSizeProp.values[vp].value,
      px: fontSizeProp.values[vp].px,
      lineHeight: lineHeightProp?.values[vp]?.value ?? "—",
    }));
}

function getOrderedTokens(
  manifest: TypeSpecimenManifest,
): TypeSpecimenManifestToken[] {
  const groupsByName = new Map(
    manifest.groups.map((group) => [group.name, group.tokens]),
  );
  const ordered: TypeSpecimenManifestToken[] = [];
  const visited = new Set<string>();

  for (const stepName of STEP_ORDER) {
    const stepTokens = groupsByName.get(stepName);
    if (!stepTokens) continue;
    ordered.push(...stepTokens);
    visited.add(stepName);
  }

  for (const group of manifest.groups) {
    if (visited.has(group.name)) continue;
    ordered.push(...group.tokens);
  }

  return ordered;
}

class TypeSpecimenViewModelBuilder {
  private readonly orderedViewports: string[];
  private readonly orderedTokens: TypeSpecimenManifestToken[];

  constructor(private readonly manifest: TypeSpecimenManifest) {
    this.orderedViewports = manifest.viewports.map((v) => v.name);
    this.orderedTokens = getOrderedTokens(manifest);
  }

  get tokens(): TypeSpecimenManifestToken[] {
    return this.orderedTokens;
  }

  get scaleHeading(): string {
    return this.manifest.scale
      ? `${formatScaleName(this.manifest.scale.name)} Typography Scale`
      : "Typography Scale";
  }

  buildRows(): TokenRowModel[] {
    return this.orderedTokens.map((token) => this.buildTokenRow(token));
  }

  private buildTokenRow(token: TypeSpecimenManifestToken): TokenRowModel {
    const fontSizes = getFontSizeValues(token, this.orderedViewports);
    return {
      token,
      cssVar:
        token.properties["font-size"]?.cssVar ??
        `--ds-type-${token.name}-font-size`,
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
  const allTokens = viewModel.tokens;
  const rows = viewModel.buildRows();
  const scaleHeading = viewModel.scaleHeading;

  const className = [
    styles.root,
    !showSpecValues ? styles.rootSpecimenOnly : "",
    enableTextBoxTrim ? styles.rootTextBoxTrim : "",
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <div className={className}>
      {showSpecValues && (
        <div className={styles.header}>
          <h1 className={styles.title}>{scaleHeading}</h1>
          <div className={styles.meta}>
            {manifest.scale && (
              <span className={styles.badge}>
                {manifest.scale.name} · φ = {manifest.scale.ratio}
              </span>
            )}
            <span className={styles.badge}>{allTokens.length} steps</span>
            <span className={styles.badge}>
              {manifest.viewports.length} viewports
            </span>
            <span className={styles.badge}>artx {manifest.artxVersion}</span>
          </div>
        </div>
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
              <div className={styles.responsiveLabel}>
                font-size + line-height across viewports
              </div>
              <div className={styles.vpGrid}>
                {viewportMetrics.map(({ vp, fontSize, px, lineHeight }) => (
                  <div key={vp} className={styles.vpCell}>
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

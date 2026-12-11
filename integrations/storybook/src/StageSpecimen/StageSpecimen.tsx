import '../sb-variables.css';

import clsx from 'clsx';

import type { StageSpecimenManifest } from './types.js';

/**
 * Props for the StageSpecimen component.
 */
export interface StageSpecimenProps {
  manifest: StageSpecimenManifest;
  className?: string;
}

/**
 * StageSpecimen component renders the stage layout visualization.
 *
 * It shows all container widths (fullwidth, breakout, base, read) across
 * different viewports with a visual representation and CSS variable values.
 */
export function StageSpecimen({ manifest, className }: StageSpecimenProps) {
  const { viewports, groups } = manifest;

  // Get the first group (should be "stage")
  const stageGroup = groups[0];

  if (!stageGroup) {
    return <div>No stage data available</div>;
  }

  // Extract tokens and sort by name
  const tokens = [...stageGroup.tokens].sort((a, b) => a.name.localeCompare(b.name));

  // Get viewport labels
  const getViewportLabel = (vpName: string) => {
    switch (vpName) {
      case 'vps':
        return 'Mobile (0px+)';
      case 'vpxs':
        return 'Small Mobile (375px+)';
      case 'vpm':
        return 'Tablet Portrait (768px+)';
      case 'vpl':
        return 'Tablet Landscape (1024px+)';
      case 'vpxl':
        return 'Desktop (1280px+)';
      case 'vpxxl':
        return 'Wide Desktop (1600px+)';
      default:
        return vpName;
    }
  };

  const viewportLabels = viewports.map((vp) => ({
    name: vp.name,
    minWidth: vp.minWidth,
    label: getViewportLabel(vp.name),
  }));

  return (
    <div className={clsx('sb-container', className)}>
      {/* Header */}
      <header className="sb-header">
        <h1 className="sb-h3">Stage Layout</h1>
        <p className="sb-text-secondary">
          Visual representation of responsive stage containers. Each section demonstrates how
          content aligns with the grid system across viewports.
        </p>
      </header>

      {/* Viewport selector */}
      <div className="sb-legend">
        {viewportLabels.map((vp) => (
          <div key={vp.name} className="sb-legend-item">
            <span className="sb-legend-label">{vp.label}</span>
          </div>
        ))}
      </div>

      {/* CSS Variables Display */}
      <div className="sb-group">
        <h3 className="sb-h3">CSS Custom Properties</h3>
        <div className="sb-responsive-grid">
          {tokens.map((token) => (
            <div key={token.name} className="sb-cell">
              <code className="sb-code">{token.cssVar}</code>
              <div>
                {viewportLabels.map((vp) => (
                  <span key={vp.name}>{token.properties.value?.values[vp.name]?.value || '-'}</span>
                ))}
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* Code Example */}
      <div className="sb-group">
        <h3 className="sb-h3">CSS Grid Template</h3>
        <pre className="sb-code">
          {`grid-template-columns: [fullwidth-start] calc(50vw - var(--ds-stage-base-half) - var(--ds-stage-breakout)) [breakout-start] var(--ds-stage-breakout) [base-start] var(--ds-stage-read) [read-start] 1fr [read-end] var(--ds-stage-read) [base-end] var(--ds-stage-breakout) [breakout-end] calc(50vw - var(--ds-stage-base-half) - var(--ds-stage-breakout)) [fullwidth-end];`}
        </pre>
      </div>

      {/* Container Classes */}
      <div className="sb-group">
        <h3 className="sb-h3">Container Classes</h3>
        <div className="sb-responsive-grid">
          {'fullwidth breakout base read'.split(' ').map((className) => (
            <div key={className} className="sb-cell">
              <code className="sb-code">.{className}</code>
              <span>grid-column: {className};</span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

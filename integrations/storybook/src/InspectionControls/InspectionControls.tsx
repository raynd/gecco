import type { ReactNode } from 'react';

import styles from './InspectionControls.module.css';

export interface StorybookToolbarItem {
  value: string;
  title: string;
}

export interface StorybookGlobalType {
  name: string;
  description: string;
  defaultValue: string;
  toolbar: {
    dynamicTitle: boolean;
    items: StorybookToolbarItem[];
  };
}

export const typographyTextBoxGlobalType = {
  name: 'Text box',
  description: 'Fit typography specimens to their cap-height and alphabetic bounds when supported.',
  defaultValue: 'off',
  toolbar: {
    dynamicTitle: true,
    items: [
      { value: 'off', title: 'Text box off' },
      { value: 'on', title: 'Text box fit' },
    ],
  },
} satisfies StorybookGlobalType;

export const typographySpecGlobalType = {
  name: 'Typography Spec',
  description:
    'Toggle the typography value table (font-size/line-height per viewport) in TypeSpecimen.',
  defaultValue: 'show',
  toolbar: {
    dynamicTitle: true,
    items: [
      { value: 'show', title: 'Typography spec on' },
      { value: 'hide', title: 'Typography spec off' },
    ],
  },
} satisfies StorybookGlobalType;

export function isTypographySpecVisible(value: unknown): boolean {
  return value !== 'hide';
}

export const spacingSpecGlobalType = {
  name: 'Spacing Spec',
  description: 'Toggle the spacing value table (values across viewports) in SpacingSpecimen.',
  defaultValue: 'show',
  toolbar: {
    dynamicTitle: true,
    items: [
      { value: 'show', title: 'Spacing spec on' },
      { value: 'hide', title: 'Spacing spec off' },
    ],
  },
} satisfies StorybookGlobalType;

export function isSpacingSpecVisible(value: unknown): boolean {
  return value !== 'hide';
}

export const verticalGridGlobalType = {
  name: 'Grid',
  description: 'Overlay a horizontal rhythm grid in the canvas.',
  defaultValue: 'off',
  toolbar: {
    dynamicTitle: true,
    items: [
      { value: 'off', title: 'Grid off' },
      { value: '2', title: '2px' },
      { value: '3', title: '3px' },
      { value: '4', title: '4px' },
      { value: '5', title: '5px' },
      { value: '6', title: '6px' },
      { value: '8', title: '8px' },
      { value: '10', title: '10px' },
      { value: '12', title: '12px' },
      { value: '14', title: '14px' },
      { value: '16', title: '16px' },
      { value: '20', title: '20px' },
      { value: '24', title: '24px' },
    ],
  },
} satisfies StorybookGlobalType;

export function isTextBoxFitEnabled(value: unknown): boolean {
  return value === 'on';
}

export function parseVerticalGridSize(value: unknown): number | undefined {
  if (typeof value !== 'string' && typeof value !== 'number') return undefined;

  const size = Number(value);
  return Number.isFinite(size) && size > 0 ? size : undefined;
}

interface VerticalGridOverlayProps {
  size?: number;
  children: ReactNode;
}

export function VerticalGridOverlay({ size, children }: VerticalGridOverlayProps) {
  const isVisible = size !== undefined && Number.isFinite(size) && size > 0;

  return (
    <div className={styles.root}>
      {isVisible && (
        <div
          aria-hidden="true"
          className={styles.grid}
          style={{ backgroundSize: `100% ${size}px` }}
        />
      )}
      <div className={styles.content}>{children}</div>
    </div>
  );
}

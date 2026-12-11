/** Figma "Button Appearance" modes. */
export const BUTTON_APPEARANCES = [
  'brand-primary',
  'brand-secondary',
  'brand-ghost',
  'brand-primary-invert',
  'brand-secondary-invert',
  'brand-secondary-ghost',
  'danger',
  'danger-ghost',
  'danger-invert',
  'success',
  'success-ghost',
  'success-invert',
  'warning',
  'warning-ghost',
  'warning-invert',
] as const;

/** Figma "Button Shape" modes. */
export const BUTTON_SHAPES = [
  'standard',
  'pill',
  'sharp',
  'left-pill',
  'right-pill',
  'tab-top',
  'tab-bottom',
  'diagonal',
] as const;

/** Figma "Button Sizing" modes. */
export const BUTTON_SIZES = ['tiny', 'small', 'default', 'large'] as const;

export const BUTTON_ICON_POSITIONS = ['left', 'right'] as const;

export type ButtonAppearance = (typeof BUTTON_APPEARANCES)[number];
export type ButtonShape = (typeof BUTTON_SHAPES)[number];
export type ButtonSize = (typeof BUTTON_SIZES)[number];
export type ButtonIconPosition = (typeof BUTTON_ICON_POSITIONS)[number];

/** Which micro-component composed the button (drives layout only). */
export type ButtonLayout = 'text' | 'icon' | 'with-icon';

/** Options shared by every button micro-component. */
export interface ButtonBaseOptions {
  appearance?: ButtonAppearance;
  shape?: ButtonShape;
  size?: ButtonSize;
  disabled?: boolean;
  loading?: boolean;
  /** Renders an `<a href>` instead of a `<button>`. Fixed at render time. */
  href?: string;
  onClick?: (event: MouseEvent) => void;
}

/** Everything except `href` can change after render. */
export type ButtonPatch<TOptions extends ButtonBaseOptions> = Partial<Omit<TOptions, 'href'>>;

/** What every render function returns. */
export interface ButtonHandle<TOptions extends ButtonBaseOptions> {
  readonly element: HTMLButtonElement | HTMLAnchorElement;
  update(patch: ButtonPatch<TOptions>): void;
  destroy(): void;
}

import { createButtonBase, createIconPart, replaceIcon } from './button.base';
import type { ButtonBaseOptions, ButtonHandle } from './button.types';

export interface ButtonIconOptions extends ButtonBaseOptions {
  icon: SVGElement;
  /** Required: an icon-only button has no visible text to name it. */
  ariaLabel: string;
}

function assertAccessibleName(ariaLabel: string): void {
  if (ariaLabel.trim() === '') {
    throw new TypeError('ButtonIcon requires a non-empty ariaLabel.');
  }
}

/** Icon-only button; named via aria-label. */
export function renderButtonIcon(options: ButtonIconOptions): ButtonHandle<ButtonIconOptions> {
  assertAccessibleName(options.ariaLabel);
  const icon = createIconPart(options.icon);
  const base = createButtonBase(options, 'icon', [icon]);
  base.element.setAttribute('aria-label', options.ariaLabel);

  return {
    element: base.element,
    update(patch) {
      if (patch.icon !== undefined) replaceIcon(icon, patch.icon);
      if (patch.ariaLabel !== undefined) {
        assertAccessibleName(patch.ariaLabel);
        base.element.setAttribute('aria-label', patch.ariaLabel);
      }
      base.update(patch);
    },
    destroy: base.destroy,
  };
}

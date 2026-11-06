import { createButtonBase, createIconPart, createLabelPart, replaceIcon } from './button.base';
import type { ButtonBaseOptions, ButtonHandle, ButtonIconPosition } from './button.types';

export interface ButtonWithIconOptions extends ButtonBaseOptions {
  label: string;
  icon: SVGElement;
  /** Resolved as inline-start / inline-end, so RTL mirrors automatically. */
  iconPosition?: ButtonIconPosition;
}

/** Button with a label and a leading or trailing icon. */
export function renderButtonWithIcon(
  options: ButtonWithIconOptions,
): ButtonHandle<ButtonWithIconOptions> {
  const label = createLabelPart(options.label);
  const icon = createIconPart(options.icon);
  const base = createButtonBase(options, 'with-icon', []);
  const { element } = base;

  const place = (position: ButtonIconPosition): void => {
    element.dataset.iconPosition = position;
    if (position === 'left') element.replaceChildren(icon, label);
    else element.replaceChildren(label, icon);
  };
  place(options.iconPosition ?? 'left');

  return {
    element,
    update(patch) {
      if (patch.label !== undefined) label.textContent = patch.label;
      if (patch.icon !== undefined) replaceIcon(icon, patch.icon);
      if (patch.iconPosition !== undefined) place(patch.iconPosition);
      base.update(patch);
    },
    destroy: base.destroy,
  };
}

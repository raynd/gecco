import { createButtonBase, createLabelPart } from './button.base';
import type { ButtonBaseOptions, ButtonHandle } from './button.types';

export interface ButtonTextOptions extends ButtonBaseOptions {
  label: string;
}

/** Text-only button. */
export function renderButtonText(options: ButtonTextOptions): ButtonHandle<ButtonTextOptions> {
  const label = createLabelPart(options.label);
  const base = createButtonBase(options, 'text', [label]);

  return {
    element: base.element,
    update(patch) {
      if (patch.label !== undefined) label.textContent = patch.label;
      base.update(patch);
    },
    destroy: base.destroy,
  };
}

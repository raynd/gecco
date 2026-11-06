import { type ButtonStateOptions, createButtonStateMachine } from './button.state';
import type { ButtonBaseOptions, ButtonLayout, ButtonPatch } from './button.types';

/**
 * Bare primitive shared by every button micro-component: semantic element,
 * mode attributes and the state machine. It knows nothing about content —
 * micro-components compose their parts into it.
 */
export interface ButtonBase {
  readonly element: HTMLButtonElement | HTMLAnchorElement;
  update(patch: ButtonPatch<ButtonBaseOptions>): void;
  destroy(): void;
}

function createElement(href: string | undefined): HTMLButtonElement | HTMLAnchorElement {
  if (href === undefined) {
    const button = document.createElement('button');
    button.type = 'button';
    return button;
  }
  const anchor = document.createElement('a');
  anchor.href = href;
  return anchor;
}

function applyModes(element: HTMLElement, patch: ButtonPatch<ButtonBaseOptions>): void {
  if (patch.appearance !== undefined) element.dataset.appearance = patch.appearance;
  if (patch.shape !== undefined) element.dataset.shape = patch.shape;
  if (patch.size !== undefined) element.dataset.size = patch.size;
}

function pickStateOptions(patch: ButtonPatch<ButtonBaseOptions>): ButtonStateOptions {
  const options: ButtonStateOptions = {};
  if (patch.disabled !== undefined) options.disabled = patch.disabled;
  if (patch.loading !== undefined) options.loading = patch.loading;
  if ('onClick' in patch) options.onClick = patch.onClick;
  return options;
}

export function createButtonBase(
  options: ButtonBaseOptions,
  layout: ButtonLayout,
  parts: readonly Node[],
): ButtonBase {
  const element = createElement(options.href);
  element.className = 'artx-button';
  element.dataset.layout = layout;
  // Modes are always written, so the DOM is self-describing for tools and agents.
  applyModes(element, {
    appearance: options.appearance ?? 'brand-primary',
    shape: options.shape ?? 'standard',
    size: options.size ?? 'default',
  });
  element.append(...parts);

  const machine = createButtonStateMachine(element, pickStateOptions(options));

  return {
    element,
    update(patch) {
      applyModes(element, patch);
      machine.update(pickStateOptions(patch));
    },
    destroy: () => machine.destroy(),
  };
}

export function createLabelPart(text: string): HTMLSpanElement {
  const part = document.createElement('span');
  part.dataset.part = 'label';
  part.textContent = text;
  return part;
}

function prepareIcon(icon: SVGElement): SVGElement {
  // Clone so one icon definition can be reused across many buttons.
  const clone = icon.cloneNode(true) as SVGElement;
  clone.setAttribute('aria-hidden', 'true');
  clone.setAttribute('focusable', 'false');
  return clone;
}

export function createIconPart(icon: SVGElement): HTMLSpanElement {
  const part = document.createElement('span');
  part.dataset.part = 'icon';
  part.setAttribute('aria-hidden', 'true');
  part.append(prepareIcon(icon));
  return part;
}

export function replaceIcon(part: HTMLElement, icon: SVGElement): void {
  part.replaceChildren(prepareIcon(icon));
}

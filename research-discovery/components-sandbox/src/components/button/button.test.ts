import { afterEach, describe, expect, it, vi } from 'vitest';
import { renderButtonIcon } from './button-icon';
import { renderButtonText } from './button-text';
import { renderButtonWithIcon } from './button-with-icon';

const svg = (): SVGElement => document.createElementNS('http://www.w3.org/2000/svg', 'svg');

const partOrder = (element: HTMLElement): string[] =>
  Array.from(element.children, (child) => (child as HTMLElement).dataset.part ?? '?');

afterEach(() => {
  document.body.replaceChildren();
});

describe('renderButtonText', () => {
  it('renders a semantic, self-describing <button>', () => {
    const { element } = renderButtonText({ label: 'Save' });
    expect(element.tagName).toBe('BUTTON');
    expect(element.getAttribute('type')).toBe('button');
    expect(element.className).toBe('artx-button');
    expect(element.dataset).toMatchObject({
      layout: 'text',
      appearance: 'brand-primary',
      shape: 'standard',
      size: 'default',
      state: 'default',
    });
    expect(element.textContent).toBe('Save');
  });

  it('renders an <a> when href is given', () => {
    const { element } = renderButtonText({ label: 'Docs', href: '/docs' });
    expect(element.tagName).toBe('A');
    expect(element.getAttribute('href')).toBe('/docs');
  });

  it('updates modes, label and state in place', () => {
    const handle = renderButtonText({ label: 'Save' });
    handle.update({ label: 'Saving', appearance: 'success', size: 'large', loading: true });
    const { element } = handle;
    expect(element.textContent).toBe('Saving');
    expect(element.dataset).toMatchObject({
      appearance: 'success',
      size: 'large',
      loading: 'true',
    });
    expect(element.getAttribute('aria-busy')).toBe('true');
  });

  it('wires onClick through the state machine', () => {
    const onClick = vi.fn();
    const handle = renderButtonText({ label: 'Go', onClick });
    handle.element.click();
    handle.update({ disabled: true });
    handle.element.click();
    expect(onClick).toHaveBeenCalledOnce();
  });
});

describe('renderButtonIcon', () => {
  it('is named by aria-label and hides the icon from assistive tech', () => {
    const { element } = renderButtonIcon({ icon: svg(), ariaLabel: 'Delete' });
    expect(element.dataset.layout).toBe('icon');
    expect(element.getAttribute('aria-label')).toBe('Delete');
    const part = element.querySelector('[data-part="icon"]');
    expect(part?.getAttribute('aria-hidden')).toBe('true');
    expect(part?.querySelector('svg')?.getAttribute('focusable')).toBe('false');
  });

  it('requires a non-empty accessible name', () => {
    expect(() => renderButtonIcon({ icon: svg(), ariaLabel: '  ' })).toThrow(TypeError);
    const handle = renderButtonIcon({ icon: svg(), ariaLabel: 'Close' });
    expect(() => handle.update({ ariaLabel: '' })).toThrow(TypeError);
  });

  it('clones the icon so one definition can serve many buttons', () => {
    const icon = svg();
    const a = renderButtonIcon({ icon, ariaLabel: 'A' });
    const b = renderButtonIcon({ icon, ariaLabel: 'B' });
    expect(a.element.querySelector('svg')).not.toBe(icon);
    expect(b.element.querySelector('svg')).not.toBeNull();
  });
});

describe('renderButtonWithIcon', () => {
  it('places the icon left by default and right on request', () => {
    const left = renderButtonWithIcon({ label: 'Add', icon: svg() });
    expect(left.element.dataset.iconPosition).toBe('left');
    expect(partOrder(left.element)).toEqual(['icon', 'label']);

    const right = renderButtonWithIcon({ label: 'Next', icon: svg(), iconPosition: 'right' });
    expect(partOrder(right.element)).toEqual(['label', 'icon']);
  });

  it('moves the icon on update without recreating the element', () => {
    const handle = renderButtonWithIcon({ label: 'Add', icon: svg() });
    const { element } = handle;
    handle.update({ iconPosition: 'right', label: 'Added' });
    expect(handle.element).toBe(element);
    expect(partOrder(element)).toEqual(['label', 'icon']);
    expect(element.textContent).toBe('Added');
  });
});

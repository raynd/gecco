import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  type ButtonContext,
  type ButtonEvent,
  createButtonContext,
  createButtonStateMachine,
  deriveState,
  transition,
} from './button.state';

const run = (events: ButtonEvent[], ctx: ButtonContext = createButtonContext()): ButtonContext =>
  events.reduce(transition, ctx);

describe('transition / deriveState (pure)', () => {
  it('starts in default', () => {
    expect(deriveState(createButtonContext())).toBe('default');
  });

  it('walks hover → active → hover → default', () => {
    const hovered = run([{ type: 'POINTER_ENTER' }]);
    expect(deriveState(hovered)).toBe('hover');
    const pressed = run([{ type: 'PRESS_START' }], hovered);
    expect(deriveState(pressed)).toBe('active');
    const released = run([{ type: 'PRESS_END' }], pressed);
    expect(deriveState(released)).toBe('hover');
    expect(deriveState(run([{ type: 'POINTER_LEAVE' }], released))).toBe('default');
  });

  it('cancels a press when the pointer leaves', () => {
    const ctx = run([
      { type: 'POINTER_ENTER' },
      { type: 'PRESS_START' },
      { type: 'POINTER_LEAVE' },
    ]);
    expect(ctx.pressed).toBe(false);
    expect(deriveState(ctx)).toBe('default');
  });

  it('reports focus only when not hovered or pressed', () => {
    const focused = run([{ type: 'FOCUS', visible: true }]);
    expect(deriveState(focused)).toBe('focus');
    expect(deriveState(run([{ type: 'POINTER_ENTER' }], focused))).toBe('hover');
  });

  it('upgrades pointer focus to focus-visible on keyboard interaction', () => {
    const ctx = run([{ type: 'FOCUS', visible: false }, { type: 'KEYBOARD_MODALITY' }]);
    expect(ctx.focusVisible).toBe(true);
    expect(run([{ type: 'KEYBOARD_MODALITY' }]).focusVisible).toBe(false);
  });

  it('applies priority disabled > loading > active > hover > focus', () => {
    const busy = run([
      { type: 'FOCUS', visible: true },
      { type: 'POINTER_ENTER' },
      { type: 'PRESS_START' },
    ]);
    expect(deriveState(busy)).toBe('active');
    const loading = run([{ type: 'SET_LOADING', value: true }], busy);
    expect(deriveState(loading)).toBe('loading');
    expect(deriveState(run([{ type: 'SET_DISABLED', value: true }], loading))).toBe('disabled');
  });

  it('ignores presses while disabled or loading', () => {
    expect(run([{ type: 'PRESS_START' }], createButtonContext({ disabled: true })).pressed).toBe(
      false,
    );
    expect(run([{ type: 'PRESS_START' }], createButtonContext({ loading: true })).pressed).toBe(
      false,
    );
  });

  it('drops focus when disabled', () => {
    const ctx = run([
      { type: 'FOCUS', visible: true },
      { type: 'SET_DISABLED', value: true },
    ]);
    expect(ctx.focused).toBe(false);
    expect(ctx.focusVisible).toBe(false);
  });

  it('returns the same object for no-op events', () => {
    const ctx = createButtonContext();
    expect(transition(ctx, { type: 'PRESS_END' })).toBe(ctx);
    expect(transition(ctx, { type: 'SET_DISABLED', value: false })).toBe(ctx);
  });
});

describe('createButtonStateMachine (DOM binding)', () => {
  afterEach(() => {
    document.body.replaceChildren();
  });

  const setup = (tag: 'button' | 'a' = 'button') => {
    const node = document.createElement(tag);
    if (tag === 'a') node.setAttribute('href', '/docs');
    document.body.append(node);
    return node;
  };

  const pointer = (node: HTMLElement, type: string, init: PointerEventInit = {}): void => {
    node.dispatchEvent(new PointerEvent(type, { pointerType: 'mouse', button: 0, ...init }));
  };

  it('mirrors pointer interaction onto data-state', () => {
    const node = setup();
    createButtonStateMachine(node);
    expect(node.dataset.state).toBe('default');
    pointer(node, 'pointerenter');
    expect(node.dataset.state).toBe('hover');
    pointer(node, 'pointerdown');
    expect(node.dataset.state).toBe('active');
    pointer(node, 'pointerup');
    expect(node.dataset.state).toBe('hover');
    pointer(node, 'pointerleave');
    expect(node.dataset.state).toBe('default');
  });

  it('ignores touch hover (no sticky hover on touch devices)', () => {
    const node = setup();
    createButtonStateMachine(node);
    pointer(node, 'pointerenter', { pointerType: 'touch' });
    expect(node.dataset.state).toBe('default');
  });

  it('shows active while an activation key is held', () => {
    const node = setup();
    createButtonStateMachine(node);
    node.dispatchEvent(new KeyboardEvent('keydown', { key: ' ' }));
    expect(node.dataset.state).toBe('active');
    node.dispatchEvent(new KeyboardEvent('keyup', { key: ' ' }));
    expect(node.dataset.state).toBe('default');
  });

  it('sets focus attributes on focus and clears them on blur', () => {
    const node = setup();
    createButtonStateMachine(node);
    node.dispatchEvent(new FocusEvent('focus'));
    expect(node.dataset.state).toBe('focus');
    node.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab' }));
    expect(node.dataset.focusVisible).toBe('true');
    node.dispatchEvent(new FocusEvent('blur'));
    expect(node.dataset.state).toBe('default');
    expect(node.hasAttribute('data-focus-visible')).toBe(false);
  });

  it('uses native disabled on <button>', () => {
    const node = setup();
    const machine = createButtonStateMachine(node, { disabled: true });
    expect((node as HTMLButtonElement).disabled).toBe(true);
    expect(node.dataset.disabled).toBe('true');
    expect(node.dataset.state).toBe('disabled');
    machine.update({ disabled: false });
    expect((node as HTMLButtonElement).disabled).toBe(false);
    expect(node.hasAttribute('data-disabled')).toBe(false);
  });

  it('keeps a loading <button> focusable but busy and blocked', () => {
    const node = setup();
    const onClick = vi.fn();
    createButtonStateMachine(node, { loading: true, onClick });
    expect((node as HTMLButtonElement).disabled).toBe(false);
    expect(node.getAttribute('aria-busy')).toBe('true');
    expect(node.getAttribute('aria-disabled')).toBe('true');
    expect(node.dataset.loading).toBe('true');
    node.click();
    expect(onClick).not.toHaveBeenCalled();
  });

  it('blocks other click listeners while loading', () => {
    const node = setup();
    const other = vi.fn();
    node.addEventListener('click', other);
    const machine = createButtonStateMachine(node, { loading: true });
    node.click();
    expect(other).not.toHaveBeenCalled();
    machine.update({ loading: false });
    node.click();
    expect(other).toHaveBeenCalledOnce();
  });

  it('disables links by removing href and restores it afterwards', () => {
    const node = setup('a');
    const machine = createButtonStateMachine(node, { disabled: true });
    expect(node.hasAttribute('href')).toBe(false);
    expect(node.getAttribute('role')).toBe('link');
    expect(node.getAttribute('aria-disabled')).toBe('true');
    machine.update({ disabled: false });
    expect(node.getAttribute('href')).toBe('/docs');
    expect(node.hasAttribute('role')).toBe(false);
    expect(node.hasAttribute('aria-disabled')).toBe(false);
  });

  it('calls onClick and supports swapping the handler', () => {
    const node = setup();
    const first = vi.fn();
    const second = vi.fn();
    const machine = createButtonStateMachine(node, { onClick: first });
    node.click();
    machine.update({ onClick: second });
    node.click();
    expect(first).toHaveBeenCalledOnce();
    expect(second).toHaveBeenCalledOnce();
  });

  it('detaches every listener on destroy and resets transient state', () => {
    const node = setup();
    const onClick = vi.fn();
    const machine = createButtonStateMachine(node, { onClick });
    pointer(node, 'pointerenter');
    machine.destroy();
    expect(node.dataset.state).toBe('default');
    pointer(node, 'pointerenter');
    node.click();
    expect(node.dataset.state).toBe('default');
    expect(onClick).not.toHaveBeenCalled();
  });
});

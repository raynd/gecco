/**
 * Framework-agnostic button state machine.
 *
 * Two layers, both free of styling concerns:
 *   1. a pure reducer (`transition` + `deriveState`) — trivially testable,
 *      portable to any renderer or a Zag.js machine later;
 *   2. a DOM binding (`createButtonStateMachine`) that feeds DOM events into
 *      the reducer and mirrors the result onto data/ARIA attributes.
 */

export const BUTTON_STATES = [
  'default',
  'hover',
  'active',
  'focus',
  'disabled',
  'loading',
] as const;

export type ButtonState = (typeof BUTTON_STATES)[number];

export interface ButtonContext {
  readonly disabled: boolean;
  readonly loading: boolean;
  readonly hovered: boolean;
  readonly pressed: boolean;
  readonly focused: boolean;
  readonly focusVisible: boolean;
}

export type ButtonEvent =
  | { type: 'POINTER_ENTER' }
  | { type: 'POINTER_LEAVE' }
  | { type: 'PRESS_START' }
  | { type: 'PRESS_END' }
  | { type: 'FOCUS'; visible: boolean }
  | { type: 'KEYBOARD_MODALITY' }
  | { type: 'BLUR' }
  | { type: 'SET_DISABLED'; value: boolean }
  | { type: 'SET_LOADING'; value: boolean };

export interface ButtonStateOptions {
  disabled?: boolean;
  loading?: boolean;
  onClick?: (event: MouseEvent) => void;
}

export interface ButtonStateMachine {
  getState(): ButtonState;
  getContext(): ButtonContext;
  update(options: ButtonStateOptions): void;
  /** Detaches all listeners. Disabled/loading attributes are kept. */
  destroy(): void;
}

export function createButtonContext(options: ButtonStateOptions = {}): ButtonContext {
  return {
    disabled: options.disabled ?? false,
    loading: options.loading ?? false,
    hovered: false,
    pressed: false,
    focused: false,
    focusVisible: false,
  };
}

const isBlocked = (ctx: ButtonContext): boolean => ctx.disabled || ctx.loading;

/** Pure reducer. Returns the same object when nothing changed. */
export function transition(ctx: ButtonContext, event: ButtonEvent): ButtonContext {
  switch (event.type) {
    case 'POINTER_ENTER':
      return ctx.hovered ? ctx : { ...ctx, hovered: true };
    case 'POINTER_LEAVE':
      return !ctx.hovered && !ctx.pressed ? ctx : { ...ctx, hovered: false, pressed: false };
    case 'PRESS_START':
      return isBlocked(ctx) || ctx.pressed ? ctx : { ...ctx, pressed: true };
    case 'PRESS_END':
      return ctx.pressed ? { ...ctx, pressed: false } : ctx;
    case 'FOCUS':
      return { ...ctx, focused: true, focusVisible: event.visible };
    case 'KEYBOARD_MODALITY':
      return ctx.focused && !ctx.focusVisible ? { ...ctx, focusVisible: true } : ctx;
    case 'BLUR':
      return { ...ctx, focused: false, focusVisible: false, pressed: false };
    case 'SET_DISABLED':
      if (ctx.disabled === event.value) return ctx;
      // A disabled control leaves the focus order, so focus is dropped too.
      return event.value
        ? { ...ctx, disabled: true, pressed: false, focused: false, focusVisible: false }
        : { ...ctx, disabled: false };
    case 'SET_LOADING':
      if (ctx.loading === event.value) return ctx;
      return { ...ctx, loading: event.value, pressed: false };
  }
}

/** Priority: disabled > loading > active > hover > focus > default. */
export function deriveState(ctx: ButtonContext): ButtonState {
  if (ctx.disabled) return 'disabled';
  if (ctx.loading) return 'loading';
  if (ctx.pressed) return 'active';
  if (ctx.hovered) return 'hover';
  if (ctx.focused) return 'focus';
  return 'default';
}

function setFlag(node: HTMLElement, name: string, on: boolean): void {
  if (on) node.setAttribute(name, 'true');
  else node.removeAttribute(name);
}

function matchesFocusVisible(node: HTMLElement): boolean {
  try {
    return node.matches(':focus-visible');
  } catch {
    // Engines without :focus-visible: indicate focus (accessible default).
    return true;
  }
}

const isActivationKey = (event: KeyboardEvent, nativeButton: boolean): boolean =>
  event.key === 'Enter' || (nativeButton && event.key === ' ');

export function createButtonStateMachine(
  node: HTMLElement,
  options: ButtonStateOptions = {},
): ButtonStateMachine {
  const isNativeButton = node.tagName === 'BUTTON';
  const isAnchor = node.tagName === 'A';
  let ctx = createButtonContext(options);
  let onClick = options.onClick;
  let storedHref = node.getAttribute('href');
  let destroyed = false;

  const sync = (): void => {
    node.setAttribute('data-state', deriveState(ctx));
    setFlag(node, 'data-disabled', ctx.disabled);
    setFlag(node, 'data-loading', ctx.loading);
    setFlag(node, 'data-focus-visible', ctx.focused && ctx.focusVisible);
    setFlag(node, 'aria-busy', ctx.loading);

    if (isNativeButton) {
      // Native `disabled` for disabled; loading stays focusable (no focus loss
      // mid-action) and is announced as unavailable via aria-disabled.
      (node as HTMLButtonElement).disabled = ctx.disabled;
      setFlag(node, 'aria-disabled', ctx.loading && !ctx.disabled);
      return;
    }

    setFlag(node, 'aria-disabled', isBlocked(ctx));
    if (!isAnchor) return;
    if (ctx.disabled) {
      // A disabled link has no href (not focusable, not navigable) but keeps link semantics.
      storedHref = node.getAttribute('href') ?? storedHref;
      node.removeAttribute('href');
      node.setAttribute('role', 'link');
    } else if (storedHref !== null) {
      node.setAttribute('href', storedHref);
      node.removeAttribute('role');
    }
  };

  const send = (event: ButtonEvent): void => {
    const next = transition(ctx, event);
    if (next === ctx) return;
    ctx = next;
    sync();
  };

  const onPointerEnter = (event: PointerEvent): void => {
    if (event.pointerType !== 'touch') send({ type: 'POINTER_ENTER' });
  };
  const onPointerLeave = (): void => send({ type: 'POINTER_LEAVE' });
  const onPointerDown = (event: PointerEvent): void => {
    if (event.button === 0) send({ type: 'PRESS_START' });
  };
  const onPointerUp = (): void => send({ type: 'PRESS_END' });
  const onFocus = (): void => send({ type: 'FOCUS', visible: matchesFocusVisible(node) });
  const onBlur = (): void => send({ type: 'BLUR' });
  const onKeyDown = (event: KeyboardEvent): void => {
    if (event.metaKey || event.altKey || event.ctrlKey) return;
    send({ type: 'KEYBOARD_MODALITY' });
    if (!event.repeat && isActivationKey(event, isNativeButton)) send({ type: 'PRESS_START' });
  };
  const onKeyUp = (event: KeyboardEvent): void => {
    if (isActivationKey(event, isNativeButton)) send({ type: 'PRESS_END' });
  };
  // Capture phase: blocked activations never reach other listeners.
  const onClickCapture = (event: MouseEvent): void => {
    if (isBlocked(ctx)) {
      event.preventDefault();
      event.stopImmediatePropagation();
      return;
    }
    onClick?.(event);
  };

  const listeners: ReadonlyArray<[string, EventListener, boolean]> = [
    ['pointerenter', onPointerEnter as EventListener, false],
    ['pointerleave', onPointerLeave, false],
    ['pointerdown', onPointerDown as EventListener, false],
    ['pointerup', onPointerUp, false],
    ['pointercancel', onPointerUp, false],
    ['focus', onFocus, false],
    ['blur', onBlur, false],
    ['keydown', onKeyDown as EventListener, false],
    ['keyup', onKeyUp as EventListener, false],
    ['click', onClickCapture as EventListener, true],
  ];

  for (const [type, listener, capture] of listeners) {
    node.addEventListener(type, listener, capture);
  }
  sync();

  return {
    getState: () => deriveState(ctx),
    getContext: () => ctx,
    update(next) {
      if (destroyed) return;
      if (next.disabled !== undefined) send({ type: 'SET_DISABLED', value: next.disabled });
      if (next.loading !== undefined) send({ type: 'SET_LOADING', value: next.loading });
      if ('onClick' in next) onClick = next.onClick;
    },
    destroy() {
      if (destroyed) return;
      destroyed = true;
      for (const [type, listener, capture] of listeners) {
        node.removeEventListener(type, listener, capture);
      }
      ctx = { ...ctx, hovered: false, pressed: false, focused: false, focusVisible: false };
      sync();
    },
  };
}

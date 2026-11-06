import {
  BUTTON_APPEARANCES,
  BUTTON_ICON_POSITIONS,
  BUTTON_SHAPES,
  BUTTON_SIZES,
  type ButtonAppearance,
  type ButtonBaseOptions,
  type ButtonIconPosition,
  type ButtonShape,
  type ButtonSize,
  renderButtonIcon,
  renderButtonText,
  renderButtonWithIcon,
} from '../components/button';
import { h } from './dom';
import { icon } from './icons';

const COMPONENTS = ['ButtonText', 'ButtonIcon', 'ButtonWithIcon'] as const;
type Component = (typeof COMPONENTS)[number];

interface PlaygroundState {
  component: Component;
  appearance: ButtonAppearance;
  shape: ButtonShape;
  size: ButtonSize;
  iconPosition: ButtonIconPosition;
  label: string;
  disabled: boolean;
  loading: boolean;
  asLink: boolean;
}

interface Mounted {
  element: HTMLElement;
  apply(state: PlaygroundState): void;
  destroy(): void;
}

const OBSERVED_ATTRIBUTES = [
  'data-state',
  'data-focus-visible',
  'data-disabled',
  'data-loading',
  'aria-busy',
  'aria-disabled',
  'aria-label',
  'disabled',
  'href',
  'role',
] as const;

function field(label: string, control: HTMLElement): HTMLLabelElement {
  return h('label', { class: 'field' }, h('span', {}, label), control);
}

function select<T extends string>(
  options: readonly T[],
  value: T,
  onChange: (value: T) => void,
): HTMLSelectElement {
  const control = h(
    'select',
    {},
    ...options.map((option) => h('option', { value: option }, option)),
  );
  control.value = value;
  control.addEventListener('change', () => onChange(control.value as T));
  return control;
}

function checkbox(checked: boolean, onChange: (value: boolean) => void): HTMLInputElement {
  const control = h('input', { type: 'checkbox' });
  control.checked = checked;
  control.addEventListener('change', () => onChange(control.checked));
  return control;
}

export function playgroundSection(): HTMLElement {
  const state: PlaygroundState = {
    component: 'ButtonWithIcon',
    appearance: 'brand-primary',
    shape: 'standard',
    size: 'default',
    iconPosition: 'left',
    label: 'Download report',
    disabled: false,
    loading: false,
    asLink: false,
  };

  const stage = h('div', { class: 'playground-stage' });
  const attributes = h('dl', { class: 'playground-attributes' });
  const markup = h('code');
  const clicks = h('output', {}, '0');
  let clickCount = 0;
  let current: Mounted | null = null;

  const onClick = (event: MouseEvent): void => {
    if (state.asLink) event.preventDefault();
    clickCount += 1;
    clicks.value = String(clickCount);
  };

  const report = (): void => {
    if (current === null) return;
    const { element } = current;
    attributes.replaceChildren(
      ...OBSERVED_ATTRIBUTES.flatMap((name) => [
        h('dt', {}, name),
        h('dd', {}, element.getAttribute(name) ?? '—'),
      ]),
    );
    markup.textContent = element.outerHTML;
  };
  const observer = new MutationObserver(report);

  const create = (): void => {
    current?.destroy();
    observer.disconnect();
    const common = {
      appearance: state.appearance,
      shape: state.shape,
      size: state.size,
      disabled: state.disabled,
      loading: state.loading,
      href: state.asLink ? '#playground' : undefined,
      onClick,
    };
    current = mountComponent(state, common);
    stage.replaceChildren(current.element);
    observer.observe(current.element, { attributes: true, childList: true, subtree: true });
    report();
  };

  const update = (patch: Partial<PlaygroundState>, remount = false): void => {
    Object.assign(state, patch);
    if (remount || current === null) create();
    else current.apply(state);
  };

  const controls = h(
    'div',
    { class: 'playground-controls' },
    field(
      'Component',
      select(COMPONENTS, state.component, (component) => update({ component }, true)),
    ),
    field(
      'Appearance',
      select(BUTTON_APPEARANCES, state.appearance, (appearance) => update({ appearance })),
    ),
    field(
      'Shape',
      select(BUTTON_SHAPES, state.shape, (shape) => update({ shape })),
    ),
    field(
      'Size',
      select(BUTTON_SIZES, state.size, (size) => update({ size })),
    ),
    field(
      'Icon position',
      select(BUTTON_ICON_POSITIONS, state.iconPosition, (iconPosition) => update({ iconPosition })),
    ),
    field(
      'Label / aria-label',
      (() => {
        const input = h('input', { type: 'text', value: state.label });
        input.addEventListener('input', () => update({ label: input.value || 'Button' }));
        return input;
      })(),
    ),
    h(
      'div',
      { class: 'toggles' },
      field(
        'disabled',
        checkbox(state.disabled, (disabled) => update({ disabled })),
      ),
      field(
        'loading',
        checkbox(state.loading, (loading) => update({ loading })),
      ),
      field(
        'render as <a href>',
        checkbox(state.asLink, (asLink) => update({ asLink }, true)),
      ),
    ),
  );

  create();

  return h(
    'div',
    { class: 'playground' },
    controls,
    h(
      'div',
      { class: 'playground-output' },
      h(
        'div',
        { class: 'playground-preview' },
        stage,
        h('p', { class: 'hint' }, 'onClick calls received: ', clicks),
      ),
      h('h3', {}, 'Live attributes'),
      attributes,
      h('h3', {}, 'Rendered markup'),
      h('pre', { class: 'markup' }, markup),
    ),
  );
}

function mountComponent(state: PlaygroundState, common: ButtonBaseOptions): Mounted {
  switch (state.component) {
    case 'ButtonText': {
      const handle = renderButtonText({ ...common, label: state.label });
      return {
        element: handle.element,
        apply: (s) => handle.update({ ...modes(s), label: s.label }),
        destroy: handle.destroy,
      };
    }
    case 'ButtonIcon': {
      const handle = renderButtonIcon({
        ...common,
        icon: icon('download'),
        ariaLabel: state.label,
      });
      return {
        element: handle.element,
        apply: (s) => handle.update({ ...modes(s), ariaLabel: s.label }),
        destroy: handle.destroy,
      };
    }
    case 'ButtonWithIcon': {
      const handle = renderButtonWithIcon({
        ...common,
        label: state.label,
        icon: icon('download'),
        iconPosition: state.iconPosition,
      });
      return {
        element: handle.element,
        apply: (s) => handle.update({ ...modes(s), label: s.label, iconPosition: s.iconPosition }),
        destroy: handle.destroy,
      };
    }
  }
}

const modes = (s: PlaygroundState) => ({
  appearance: s.appearance,
  shape: s.shape,
  size: s.size,
  disabled: s.disabled,
  loading: s.loading,
});

import {
  BUTTON_APPEARANCES,
  BUTTON_SHAPES,
  BUTTON_SIZES,
  BUTTON_STATES,
  type ButtonAppearance,
  type ButtonState,
  renderButtonIcon,
  renderButtonText,
  renderButtonWithIcon,
} from '../components/button';
import { h } from './dom';
import { icon } from './icons';
import { collectResponsiveProperties, pinViewport, VIEWPORTS } from './viewport-pin';

const afterMount: Array<() => void> = [];

/** Runs measurements once the galleries are attached and styled. */
export function flushAfterMount(): void {
  requestAnimationFrame(() => {
    for (const task of afterMount.splice(0)) task();
  });
}

const INTENTS = [
  {
    name: 'brand-primary',
    solid: 'brand-primary',
    ghost: 'brand-ghost',
    invert: 'brand-primary-invert',
  },
  {
    name: 'brand-secondary',
    solid: 'brand-secondary',
    ghost: 'brand-secondary-ghost',
    invert: 'brand-secondary-invert',
  },
  { name: 'danger', solid: 'danger', ghost: 'danger-ghost', invert: 'danger-invert' },
  { name: 'success', solid: 'success', ghost: 'success-ghost', invert: 'success-invert' },
  { name: 'warning', solid: 'warning', ghost: 'warning-ghost', invert: 'warning-invert' },
] as const satisfies ReadonlyArray<{
  name: string;
  solid: ButtonAppearance;
  ghost: ButtonAppearance;
  invert: ButtonAppearance;
}>;

const isInvert = (appearance: ButtonAppearance): boolean => appearance.endsWith('-invert');

function specimen(content: Node, caption: string, inverse = false): HTMLElement {
  return h(
    'figure',
    { class: inverse ? 'specimen surface-inverse' : 'specimen' },
    h('div', { class: 'specimen-stage' }, content),
    h('figcaption', {}, h('code', {}, caption)),
  );
}

function metrics(button: HTMLElement): HTMLOutputElement {
  const output = h('output', { class: 'metric' }, '…');
  afterMount.push(() => {
    const { height } = button.getBoundingClientRect();
    const { fontSize } = getComputedStyle(button);
    output.value = `${Math.round(height * 10) / 10}px high · ${fontSize}`;
  });
  return output;
}

export function microComponentsSection(): HTMLElement {
  const items: Array<[string, HTMLElement]> = [
    ['ButtonText', renderButtonText({ label: 'Save changes' }).element],
    [
      'ButtonIcon',
      renderButtonIcon({
        icon: icon('trash'),
        ariaLabel: 'Delete item',
        appearance: 'danger-ghost',
      }).element,
    ],
    [
      'ButtonWithIcon · left',
      renderButtonWithIcon({ label: 'Add item', icon: icon('plus') }).element,
    ],
    [
      'ButtonWithIcon · right',
      renderButtonWithIcon({
        label: 'Continue',
        icon: icon('arrowRight'),
        iconPosition: 'right',
        appearance: 'brand-secondary',
      }).element,
    ],
    [
      'ButtonText · <a href>',
      renderButtonText({ label: 'Read the docs', href: '#playground', appearance: 'brand-ghost' })
        .element,
    ],
  ];
  return h('div', { class: 'specimens' }, ...items.map(([caption, el]) => specimen(el, caption)));
}

export function appearancesSection(): HTMLElement {
  const head = h(
    'tr',
    {},
    ...['Intent', 'solid', 'ghost', 'invert · on inverse surface'].map((label) =>
      h('th', { scope: 'col' }, label),
    ),
  );
  const rows = INTENTS.map((intent) =>
    h(
      'tr',
      {},
      h('th', { scope: 'row' }, intent.name),
      ...[intent.solid, intent.ghost, intent.invert].map((appearance) =>
        h(
          'td',
          { class: isInvert(appearance) ? 'surface-inverse' : '' },
          h(
            'div',
            { class: 'cluster' },
            renderButtonText({ label: 'Button', appearance }).element,
            renderButtonIcon({
              icon: icon('check'),
              ariaLabel: `Confirm (${appearance})`,
              appearance,
            }).element,
          ),
          h('code', { class: 'cell-caption' }, appearance),
        ),
      ),
    ),
  );
  return h(
    'div',
    { class: 'table-scroll' },
    h('table', {}, h('thead', {}, head), h('tbody', {}, ...rows)),
  );
}

/** A non-interactive snapshot of one state (machine detached, attributes frozen). */
function stateSnapshot(appearance: ButtonAppearance, state: ButtonState): HTMLElement {
  const handle = renderButtonText({
    label: 'Button',
    appearance,
    disabled: state === 'disabled',
    loading: state === 'loading',
  });
  handle.destroy();
  const { element } = handle;
  if (state === 'hover' || state === 'active' || state === 'focus') element.dataset.state = state;
  if (state === 'focus') element.dataset.focusVisible = 'true';
  return element;
}

export function statesSection(): HTMLElement {
  const head = h(
    'tr',
    {},
    h('th', { scope: 'col' }, 'Appearance'),
    ...BUTTON_STATES.map((state) => h('th', { scope: 'col' }, state)),
  );
  const rows = BUTTON_APPEARANCES.map((appearance) =>
    h(
      'tr',
      { class: isInvert(appearance) ? 'surface-inverse' : '' },
      h('th', { scope: 'row' }, h('code', {}, appearance)),
      ...BUTTON_STATES.map((state) => h('td', {}, stateSnapshot(appearance, state))),
    ),
  );
  // Snapshots are visual only: inert keeps them out of focus order and the a11y tree.
  return h(
    'div',
    { class: 'table-scroll', inert: '' },
    h('table', { class: 'states' }, h('thead', {}, head), h('tbody', {}, ...rows)),
  );
}

export function shapesSection(): HTMLElement {
  const shapes = BUTTON_SHAPES.map((shape) =>
    specimen(
      h(
        'div',
        { class: 'cluster' },
        renderButtonText({ label: 'Button', shape }).element,
        renderButtonIcon({ icon: icon('plus'), ariaLabel: `Add (${shape})`, shape }).element,
      ),
      shape,
    ),
  );
  const segmented = h(
    'div',
    { class: 'segmented', role: 'group', 'aria-label': 'View range' },
    renderButtonText({ label: 'Day', shape: 'left-pill' }).element,
    renderButtonText({ label: 'Week', shape: 'sharp' }).element,
    renderButtonText({ label: 'Month', shape: 'right-pill' }).element,
  );
  const tabs = h(
    'div',
    { class: 'tabs', role: 'group', 'aria-label': 'Panels' },
    ...['Overview', 'Tokens', 'Usage'].map(
      (label) =>
        renderButtonText({ label, shape: 'tab-top', appearance: 'brand-secondary' }).element,
    ),
  );
  return h(
    'div',
    {},
    h('div', { class: 'specimens' }, ...shapes),
    h('h3', {}, 'In composition'),
    h(
      'div',
      { class: 'specimens specimens--wide' },
      specimen(segmented, 'left-pill · sharp · right-pill'),
      specimen(h('div', { class: 'tab-strip' }, tabs, h('div', { class: 'tab-panel' })), 'tab-top'),
    ),
  );
}

export function sizesSection(): HTMLElement {
  const head = h(
    'tr',
    {},
    ...['Size', 'ButtonText', 'ButtonWithIcon', 'ButtonIcon', 'Measured (current viewport)'].map(
      (label) => h('th', { scope: 'col' }, label),
    ),
  );
  const rows = BUTTON_SIZES.map((size) => {
    const text = renderButtonText({ label: 'Button', size }).element;
    return h(
      'tr',
      {},
      h('th', { scope: 'row' }, h('code', {}, size)),
      h('td', {}, text),
      h(
        'td',
        {},
        h(
          'div',
          { class: 'cluster' },
          renderButtonWithIcon({ label: 'Download', icon: icon('download'), size }).element,
          renderButtonWithIcon({
            label: 'Next',
            icon: icon('arrowRight'),
            iconPosition: 'right',
            size,
          }).element,
        ),
      ),
      h(
        'td',
        {},
        renderButtonIcon({ icon: icon('close'), ariaLabel: `Close (${size})`, size }).element,
      ),
      h('td', {}, metrics(text)),
    );
  });
  return h(
    'div',
    { class: 'table-scroll' },
    h('table', {}, h('thead', {}, head), h('tbody', {}, ...rows)),
  );
}

export function viewportsSection(): HTMLElement {
  const properties = collectResponsiveProperties();
  const root = getComputedStyle(document.documentElement);
  const columns = VIEWPORTS.map((viewport) => {
    const minWidth = root.getPropertyValue(`--ds-bp-${viewport}-value`).trim() || '?';
    const stage = h(
      'div',
      { class: 'viewport-stage' },
      ...BUTTON_SIZES.map((size) => {
        const button = renderButtonText({ label: size, size }).element;
        return h('div', { class: 'viewport-row' }, button, metrics(button));
      }),
    );
    // Pin only the stage so the column chrome keeps the live viewport's spacing.
    pinViewport(stage, viewport, properties);
    return h(
      'div',
      { class: 'viewport' },
      h('h3', {}, viewport, h('small', {}, ` ≥ ${minWidth}`)),
      stage,
    );
  });
  return h(
    'div',
    {},
    h('div', { class: 'viewports' }, ...columns),
    h(
      'p',
      { class: 'hint' },
      `${properties.length} responsive working variables pinned per column (spacing + button typography).`,
    ),
  );
}

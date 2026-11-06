type Child = Node | string;

/** Tiny DOM builder for the preview page (no innerHTML). */
export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  attributes: Record<string, string> = {},
  ...children: Child[]
): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, value);
  element.append(...children);
  return element;
}

export function mount(selector: string, ...children: Child[]): HTMLElement {
  const target = document.querySelector<HTMLElement>(selector);
  if (target === null) throw new Error(`Preview mount point ${selector} not found.`);
  target.append(...children);
  return target;
}

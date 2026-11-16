/**
 * Viewport pinning for side-by-side previews.
 *
 * Responsive tokens ship as static per-viewport values (`--x-vpmd`) plus a
 * working variable (`--x`) switched by media queries on :root. Pinning a
 * container re-points every working variable at one viewport's static
 * value, so all six viewport collections render on a single page. The
 * property list is discovered from the loaded stylesheets — nothing is
 * hard-coded, so new tokens are picked up automatically.
 */

export const VIEWPORTS = ['vpxs', 'vpsm', 'vpmd', 'vplg', 'vpxl', 'vpxxl'] as const;

export type Viewport = (typeof VIEWPORTS)[number];

const STATIC_PROPERTY = new RegExp(`^(--.+)-(${VIEWPORTS.join('|')})$`);

function* styleRules(rules: CSSRuleList): Generator<CSSStyleRule> {
  for (const rule of Array.from(rules)) {
    if (rule instanceof CSSStyleRule) yield rule;
    if ('cssRules' in rule) yield* styleRules((rule as CSSGroupingRule).cssRules);
  }
}

export function collectResponsiveProperties(): string[] {
  const names = new Set<string>();
  for (const sheet of Array.from(document.styleSheets)) {
    let rules: CSSRuleList;
    try {
      rules = sheet.cssRules;
    } catch {
      continue; // cross-origin sheet
    }
    for (const rule of styleRules(rules)) {
      for (const property of Array.from(rule.style)) {
        const match = STATIC_PROPERTY.exec(property);
        if (match?.[1] !== undefined) names.add(match[1]);
      }
    }
  }
  return [...names].sort();
}

export function pinViewport(
  container: HTMLElement,
  viewport: Viewport,
  properties: readonly string[],
): void {
  container.dataset.currentViewport = viewport;
  for (const name of properties) container.style.setProperty(name, `var(${name}-${viewport})`);
}

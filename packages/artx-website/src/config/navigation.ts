/**
 * Navigation configuration for Artx website
 * This drives the sidebar navigation across all pages
 */

export interface NavItem {
  title: string;
  href: string;
  status?: 'active' | 'planned' | 'deprecated';
  description?: string;
}

export interface NavGroup {
  title?: string;
  items: NavItem[];
}

export interface NavDivider {
  divider: true;
}

export type NavEntry = NavGroup | NavDivider;

export function isDivider(entry: NavEntry): entry is NavDivider {
  return 'divider' in entry && entry.divider === true;
}

export function isGroup(entry: NavEntry): entry is NavGroup {
  return 'items' in entry;
}

/**
 * Main navigation structure
 */
export const navigation: NavEntry[] = [
  {
    items: [
      { title: 'Overview', href: '/' },
      { title: 'Get Started', href: '/get-started' },
    ],
  },
  { divider: true },
  {
    title: 'Foundation',
    items: [
      { title: 'Typography', href: '/foundation/typography' },
      { title: 'Colors', href: '/foundation/colors', status: 'planned' },
      { title: 'Spacing', href: '/foundation/spacing', status: 'planned' },
      {
        title: 'Iconography',
        href: '/foundation/iconography',
        status: 'planned',
      },
    ],
  },
  { divider: true },
  {
    title: 'CLI',
    items: [{ title: 'Reference', href: '/cli' }],
  },
  { divider: true },
  {
    title: 'Specification',
    items: [
      {
        title: 'DTCG Schema',
        href: '/schemas',
        description: 'W3C Design Tokens Community Group',
      },
    ],
  },
];

/**
 * Header navigation (top bar)
 */
export const headerNav: NavItem[] = [
  { title: 'Foundation', href: '/foundation/typography' },
  { title: 'CLI', href: '/cli' },
  { title: 'GitHub', href: 'https://github.com/raynd/artx' },
];

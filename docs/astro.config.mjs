import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

export default defineConfig({
  site: 'https://nova.example.com',
  integrations: [
    starlight({
      title: 'Nova',
      description:
        'Nova — Hexagonal design system with Rust CLI for token generation. DTCG-compliant, npm-installable.',
      logo: {
        light: './src/assets/logo-light.svg',
        dark: './src/assets/logo-dark.svg',
        replacesTitle: false,
      },
      social: [
        {
          icon: 'github',
          label: 'GitHub',
          href: 'https://github.com/your-org/nova',
        },
      ],
      editLink: {
        baseUrl: 'https://github.com/your-org/nova/edit/main/docs/',
      },
      customCss: ['./src/styles/custom.css'],
      sidebar: [
        {
          label: 'Getting Started',
          items: [
            { label: 'Introduction', slug: '' },
            { label: 'Quick Start', slug: 'getting-started' },
            { label: 'Architecture', slug: 'architecture' },
          ],
        },
        {
          label: 'Foundation',
          items: [
            { label: 'Overview', slug: 'foundation/overview' },
            { label: 'Breakpoints', slug: 'foundation/breakpoints' },
            {
              label: 'Typography',
              items: [
                { label: 'Overview', slug: 'foundation/typography/overview' },
                { label: 'Modular Scales', slug: 'foundation/typography/scales' },
                { label: 'Responsive Sizing', slug: 'foundation/typography/responsive' },
                { label: 'YAML Format', slug: 'foundation/typography/yaml-format' },
              ],
            },
            { label: 'Colors', slug: 'foundation/colors' },
            { label: 'Spacing', slug: 'foundation/spacing' },
          ],
        },
        {
          label: 'Generator CLI',
          items: [
            { label: 'Overview', slug: 'cli/overview' },
            { label: 'Installation', slug: 'cli/installation' },
            { label: 'Configuration', slug: 'cli/configuration' },
            { label: 'Commands', slug: 'cli/commands' },
          ],
        },
        {
          label: 'Guides',
          items: [
            { label: 'Using in Your Project', slug: 'guides/usage' },
            { label: 'Extending Nova', slug: 'guides/extending' },
          ],
        },
      ],
      head: [
        {
          tag: 'meta',
          attrs: {
            name: 'theme-color',
            content: '#6366f1',
          },
        },
      ],
      tableOfContents: { minHeadingLevel: 2, maxHeadingLevel: 3 },
      lastUpdated: true,
    }),
  ],
});

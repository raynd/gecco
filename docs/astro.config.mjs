import starlight from '@astrojs/starlight';
// @ts-check
import { defineConfig } from 'astro/config';

// https://astro.build/config
export default defineConfig({
  site: 'https://raynd.github.io/artx',
  integrations: [
    starlight({
      title: 'Artx Documentation',
      description: 'Developer documentation for the Artx design token compiler',
      social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/raynd/artx' }],
      editLink: {
        baseUrl: 'https://github.com/raynd/artx/edit/main/docs/',
      },
      sidebar: [
        {
          label: 'About Artx',
          items: [
            { label: 'Vision', slug: 'platform/vision' },
            { label: 'Roadmap', slug: 'platform/roadmap' },
            { label: 'Documentation Taxonomy', slug: 'documentation/taxonomy' },
          ],
        },
        {
          label: 'Getting Started',
          items: [
            { label: 'Introduction', slug: 'getting-started/introduction' },
            { label: 'Installation', slug: 'getting-started/installation' },
            { label: 'Quick Start', slug: 'getting-started/quick-start' },
          ],
        },
        {
          label: 'Build & Operate',
          items: [
            { label: 'Commands', slug: 'cli/commands' },
            { label: 'Configuration', slug: 'cli/configuration' },
            { label: 'Output Formats', slug: 'cli/output-formats' },
            { label: 'CLI Internals', slug: 'cli/internals' },
          ],
        },
        {
          label: 'Token Authoring',
          items: [
            { label: 'DTCG Specification', slug: 'tokens/dtcg' },
            { label: 'Typography Tokens', slug: 'tokens/typography' },
            { label: 'Scales', slug: 'tokens/scales' },
            { label: 'Breakpoints', slug: 'tokens/breakpoints' },
          ],
        },
        {
          label: 'Renderer & Consumer Integrations',
          items: [
            { label: 'Parser (Input)', slug: 'adapters/parser' },
            { label: 'Figma Adapter (Input)', slug: 'adapters/figma' },
            { label: 'Scale Generator', slug: 'adapters/scale-generator' },
            { label: 'Renderer Overview', slug: 'adapters/renderer' },
            { label: 'CSS Renderer', slug: 'adapters/css-renderer' },
            { label: 'SCSS Renderer', slug: 'adapters/scss-renderer' },
            { label: 'JS Renderer', slug: 'adapters/js-renderer' },
            { label: 'JSON Renderer', slug: 'adapters/json-renderer' },
            { label: 'Manifest Renderer', slug: 'adapters/manifest-renderer' },
            { label: 'Storybook Renderer', slug: 'adapters/storybook-renderer' },
          ],
        },
        {
          label: 'Examples',
          items: [{ label: 'Storybook Integration', slug: 'examples/storybook' }],
        },
        {
          label: 'Architecture & Runtime',
          items: [
            { label: 'Overview', slug: 'architecture/overview' },
            { label: 'Hexagonal Architecture', slug: 'architecture/hexagonal' },
            { label: 'Viewport Model', slug: 'architecture/viewport-model' },
            { label: 'Crate Structure', slug: 'architecture/crates' },
            { label: 'DTCG Domain Model', slug: 'api/domain-models' },
            { label: 'Scale Computation', slug: 'api/typography-computation' },
            { label: 'Token Naming', slug: 'api/token-naming' },
            { label: 'Domain Errors', slug: 'api/domain-errors' },
            { label: 'Renderer Port', slug: 'api/ports' },
          ],
        },
        {
          label: 'Contributing',
          items: [
            { label: 'Development Setup', slug: 'contributing/development' },
            { label: 'Code Conventions', slug: 'contributing/conventions' },
            { label: 'Testing', slug: 'contributing/testing' },
            { label: 'Rust Guide', slug: 'contributing/rust-guide' },
          ],
        },
      ],
      customCss: ['./src/styles/custom.css'],
    }),
  ],
});

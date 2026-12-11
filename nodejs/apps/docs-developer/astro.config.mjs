import starlight from '@astrojs/starlight';
// @ts-check
import { defineConfig } from 'astro/config';
import mermaid from 'astro-mermaid';

// https://astro.build/config
export default defineConfig({
  // Placeholder canonical URL — update once a real deploy target/path for the
  // developer docs site is decided (see nodejs/apps/docs-developer/README.md).
  site: 'https://raynd.github.io/gecco-developer',
  integrations: [
    mermaid({
      theme: 'neutral',
      autoTheme: true,
    }),
    starlight({
      title: 'Gecco Developer Docs',
      description:
        'Engineering documentation for Gecco contributors: architecture, internals, and conventions',
      social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/raynd/gecco' }],
      editLink: {
        baseUrl: 'https://github.com/raynd/gecco/edit/main/nodejs/apps/docs-developer/',
      },
      sidebar: [
        {
          label: 'Overview',
          items: [{ label: 'About These Docs', slug: 'index' }],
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
          label: 'API Reference (rustdoc)',
          items: [{ label: 'Rust Crate Docs ↗', link: '/rustdoc/gecco_cli/index.html' }],
        },
        {
          label: 'Architecture Decisions',
          items: [
            { label: 'ADR Process', slug: 'decisions' },
            {
              label: '0001 — Split Consumer & Developer Docs',
              slug: 'decisions/0001-two-documentation-apps',
            },
            {
              label: '0002 — Token Application Boundary',
              slug: 'decisions/0002-token-application-boundary',
            },
            {
              label: '0003 — Configured Token Loading',
              slug: 'decisions/0003-configured-token-loading',
            },
            {
              label: '0004 — Project Build Use Case',
              slug: 'decisions/0004-project-build-use-case',
            },
            {
              label: '0005 — Token Command Use Cases',
              slug: 'decisions/0005-token-command-use-cases',
            },
            {
              label: '0006 — Single Viewport Contract',
              slug: 'decisions/0006-single-viewport-contract',
            },
            {
              label: '0007 — Component Compiler Boundary',
              slug: 'decisions/0007-component-compiler-boundary',
            },
            {
              label: '0008 — Component Spec JSON Schema',
              slug: 'decisions/0008-component-spec-json-schema',
            },
            {
              label: '0009 — Engine-Owned Workspace',
              slug: 'decisions/0009-engine-owned-workspace',
            },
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
        {
          label: 'Documentation Meta',
          items: [
            { label: 'Taxonomy', slug: 'documentation/taxonomy' },
            { label: 'Page Blueprints', slug: 'documentation/page-blueprints' },
          ],
        },
      ],
      customCss: ['./src/styles/custom.css'],
    }),
  ],
});

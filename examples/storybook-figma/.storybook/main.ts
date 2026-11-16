import path from 'node:path';
import { fileURLToPath } from 'node:url';
import type { StorybookConfig } from '@storybook/react-vite';

// Recreate __dirname for ES Modules
const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const config: StorybookConfig = {
  stories: ['../docs/**/*.mdx', '../src/**/*.mdx', '../src/**/*.stories.@(js|jsx|mjs|ts|tsx)'],
  addons: [
    '@chromatic-com/storybook',
    '@storybook/addon-vitest',
    '@storybook/addon-a11y',
    '@storybook/addon-docs',
  ],
  framework: '@storybook/react-vite',
  async viteFinal(config) {
    const { mergeConfig } = await import('vite');
    return mergeConfig(config, {
      resolve: {
        alias: {
          '@': path.resolve(__dirname, '../'),
          '@build': path.resolve(__dirname, '../build'),
          '@foundation': path.resolve(__dirname, '../src/foundation'),
        },
      },
      // The shared addon package is a local `link:` dependency that is rebuilt
      // alongside this example. Pre-bundling it would cache a stale copy in
      // `node_modules/.cache`, so new exports appear missing until the cache is
      // cleared by hand.
      optimizeDeps: {
        exclude: ['@raynd/gecco-storybook-addons'],
      },
    });
  },
};

export default config;

import type { StorybookConfig } from '@storybook/react-vite';

const config: StorybookConfig = {
  stories: ['../docs/**/*.mdx', '../components/**/*.stories.@(js|jsx|mjs|ts|tsx)'],
  addons: ['@storybook/addon-a11y', '@storybook/addon-docs'],
  framework: {
    name: '@storybook/react-vite',
    options: {},
  },
  async viteFinal(config) {
    const { mergeConfig } = await import('vite');
    return mergeConfig(config, {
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

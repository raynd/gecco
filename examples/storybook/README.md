# Colliers Storybook


Welcome to the Colliers Portal Storybook - a component library intended for use in Colliers Portal and other React, Next.JS applications.

- [Colliers Storybook](#colliers-storybook)
    - [Development](#development)
    - [Guidelines](#guidelines)
    - [Repository](#repository)
    - [Design](#design)
    - [Stylite](#stylite)
    - [Setup](#setup)
    - [Configuration](#configuration)
    - [Docs and Notes](#docs-and-notes)

### Development

### Guidelines

- [Code Guidelines](.docs/code-guidelines.md) _(not setup yet)_


- Stories and Components Folder Structure

    _Components_ and the _Storyies_ are locatated in _packages/components_. A _Component_ can have _SubComponents_ which are located in the same directory as the _Component_ itself. Similar or related Components are grouped together in one main directory (e.g. Buttons). See the file/folder structure for Button Components:

    ```bash
    # packages/components/Buttons

    ├── Button
        ├── src
          ├── Button.tsx
          └── index.ts
        └── index.ts
    ├── ButtonIcon
        ├── src
          ├── ButtonIcon.tsx
          └── index.ts
        └── index.ts
    ├── ButtonWithIcon
        ├── src
          ├── ButtonWithIcon.tsx
          └── index.ts
        └── index.ts
    ├── Styles
        └── button.module.scss
    ├── SubComponents
        ├── HTMLButtonElement.tsx
        └── index.ts
    ├── Button.stories.tsx
    ├── ButtonIcon.stories.tsx
    ├── ButtonWithIcon.stories.tsx
    ├── Buttons.docs.mdx
    └── stories.config.ts


### Repository

- [git@ssh.dev.azure.com:v3/ColliersDeutschland/Customer%20Portal/Customer%20Portal%20-%20Storybook](git@ssh.dev.azure.com:v3/ColliersDeutschland/Customer%20Portal/Customer%20Portal%20-%20Storybook)


### Design

- [Figma Designs](https://www.figma.com/file/fHIyDCVXSm6ehfPGIsOk4N/Design?type=design&node-id=100%3A5988&mode=design&t=IFWu3rkPVtWmstWI-1)

### Stylite
.stylite folder contains `*.yaml` files with `Variables` from Figma Design Files. Those files are the source for auto generated css rules by some scss mixins. Further on some stories, e.g. Colors or Typography are genereated by those yaml files. Generic `.stylite` scss mixins are located in `packages/styles/tools/mixins`

### Setup

- [Setup Info](.docs/setup.md)

### Configuration

The storybook is currently set up with the storybook preset for ViteJs. I made the decision because this bundler is more modern and faster than Webpack and this storybook should not only be used for the Collier Portal, but should also be used for other projects - i.e. a general Colliers Design System.

 

However, it is currently not possible to implement NextJs-specific things, e.g. a navigation for NextJs which requires NextJs Link Components. Additional packages would have to be installed for this. Unfortunately, it doesn't work out of the box, since NextJs works with Webpack.

The assumption is, that the implementation with NextJS Components will just require the specific dependencies, e.g. NextRouter, NextLink, NextImage. If this will not work in combination with ViteJS it's no problem to renew the Storybook installation/configuration again with the preset for NextJs. 

All components developed so far work in both cases and there would be no unwanted side effects on an implementation with Storybook Preset for NextJs.

In half a year the world will look different again, hopefully there is a ViteJs plugin for NextJs projects, or the Storybook developers have a new feature for this. At NextJs, Turbopack will come as a bundler, which will be the first choice cause it's even more performant than ViteJs.

__Important for configuration__ is the `node-sass-yaml-importer` and `ViteYaml` Plugin to read yaml files either in scss files and tsx files. This has to be transposed for webpack configuration or other implementations.

```javascript
import ViteYaml from '@modyfi/vite-plugin-yaml';
import react from '@vitejs/plugin-react-swc';
import yamlImporter from 'node-sass-yaml-importer';
import { defineConfig } from 'vite';
import path from 'path';

// https://vitejs.dev/config/
export default defineConfig({
	resolve: {
		alias: {
			'@': path.resolve(__dirname, './packages/components'),
			'@packages': path.resolve(__dirname, './packages'),
			'@root': path.resolve(__dirname, './'),
		},
	},
	plugins: [react(), ViteYaml()],
	css: {
		preprocessorOptions: {
			scss: {
				importer: yamlImporter,
				includePaths: [path.join(__dirname, '.stylite/'), path.join(__dirname, 'packages/styles/')],
			},
		},
		modules: {
			localsConvention: 'camelCase',
		},
	},
});
```

### Docs and Notes

- [How to generate an Iconsprite](.docs/icons.md)
_step by step instructions how to generate the icon sprite_

- [Todo - common todo list](.docs/todo.md)
  _things that have lasted and still have to be done_

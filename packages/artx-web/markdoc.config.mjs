import { component, defineMarkdocConfig, nodes } from '@astrojs/markdoc/config';

export default defineMarkdocConfig({
  nodes: {
    heading: {
      ...nodes.heading,
      render: component('./src/components/markdoc/Heading.astro'),
    },
    fence: {
      ...nodes.fence,
      render: component('./src/components/markdoc/CodeBlock.astro'),
      attributes: {
        ...nodes.fence.attributes,
        language: { type: String },
      },
    },
  },
  tags: {
    typescale: {
      render: component('./src/components/TypeScale.astro'),
      selfClosing: true,
    },
    callout: {
      render: component('./src/components/markdoc/Callout.astro'),
      attributes: {
        type: { type: String, default: 'note' },
        title: { type: String },
      },
    },
    preview: {
      render: component('./src/components/markdoc/Preview.astro'),
      attributes: {
        title: { type: String },
      },
    },
  },
});

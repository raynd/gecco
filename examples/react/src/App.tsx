import React from 'react';
import './App.css';
import { Body, Caption, Heading } from './components/Typography';

export function App() {
  return (
    <div className="app">
      <header>
        <Heading level={1}>Artx React Example</Heading>
        <Body variant="subtle">
          Design tokens generated from YAML and compiled to React components.
        </Body>
      </header>

      <main>
        <section>
          <Heading level={2}>Typography Components</Heading>
          <Body>
            This example demonstrates using Artx-generated tokens in React components. All
            typography is built on a modular scale for visual harmony.
          </Body>

          <div className="component-grid">
            <div className="component-card">
              <Heading level={3}>Heading Level 1</Heading>
              <Caption>Uses: --ds-typography-heading-2-fontSize</Caption>
            </div>

            <div className="component-card">
              <Heading level={4}>Heading Level 2</Heading>
              <Caption>Uses: --ds-typography-heading-3-fontSize</Caption>
            </div>

            <div className="component-card">
              <Body>Body text</Body>
              <Caption>Uses: --ds-typography-body-fontSize</Caption>
            </div>

            <div className="component-card">
              <Caption>Caption text</Caption>
              <Caption>Uses: --ds-typography-caption-fontSize</Caption>
            </div>
          </div>
        </section>

        <section>
          <Heading level={2}>How It Works</Heading>
          <Body>
            1. Tokens are defined in <code>tokens/typography.yaml</code> (DTCG format)
          </Body>
          <Body>
            2. Run <code>pnpm build</code> to compile to
            <code>src/styles/tokens.css</code> and
            <code>src/styles/tokens.js</code>
          </Body>
          <Body>3. Import components and CSS to get styled typography with design tokens</Body>
          <Body>4. Customize tokens and rebuild — components automatically use new values</Body>
        </section>

        <section>
          <Heading level={2}>Extensibility</Heading>
          <Body>
            Artx supports multiple output formats. Uncomment in
            <code>artx.config.yaml</code>:
          </Body>
          <ul>
            <li>
              <strong>CSS</strong> — Custom properties for styling
            </li>
            <li>
              <strong>SCSS</strong> — Variables and mixins for preprocessing
            </li>
            <li>
              <strong>JavaScript</strong> — ES modules with TypeScript definitions
            </li>
            <li>
              <strong>JSON</strong> — DTCG canonical token format
            </li>
          </ul>
        </section>
      </main>
    </div>
  );
}

export default App;

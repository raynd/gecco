import { STORY_RENDERED } from '@storybook/core-events';
import { addons } from '@storybook/manager-api';
import { themes } from '@storybook/theming';

addons.setConfig({
  theme: themes.light,
});

const TYPOGRAPHY_STORY_ID_PREFIX = 'foundation-typography--';
const TYPOGRAPHY_TOOLBAR_LABELS = ['spec', 'text box'];

function getToolbarButtons() {
  return Array.from(document.querySelectorAll('[role="toolbar"] button'));
}

function isTypographyToolbarButton(button) {
  const label =
    `${button.getAttribute('aria-label') ?? ''} ${button.textContent ?? ''}`.toLowerCase();
  return TYPOGRAPHY_TOOLBAR_LABELS.some((toolbarLabel) => label.includes(toolbarLabel));
}

function applyTypographyToolbarScope(isTypographyStory) {
  for (const button of getToolbarButtons()) {
    if (!isTypographyToolbarButton(button)) {
      continue;
    }
    button.style.display = isTypographyStory ? '' : 'none';
  }
}

function syncTypographyToolbarScope(storyId) {
  const isTypographyStory = storyId.startsWith(TYPOGRAPHY_STORY_ID_PREFIX);
  let runs = 0;
  const maxRuns = 4;
  const update = () => {
    applyTypographyToolbarScope(isTypographyStory);
    runs += 1;
    if (runs < maxRuns) {
      requestAnimationFrame(update);
    }
  };
  update();
}

addons.register('artx/typography-toolbar-scope', () => {
  const channel = addons.getChannel();
  channel.on(STORY_RENDERED, (storyId) => {
    if (typeof storyId === 'string') {
      syncTypographyToolbarScope(storyId);
    }
  });
});

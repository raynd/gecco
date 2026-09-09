// Registers the artx toolbar tools (typography spec, text box, grid,
// spacing spec) as manager-side addons, each scoped to the one story it's
// relevant to via `match` — Storybook's `globalTypes` toolbar has no way to
// hide an individual item per-story, so `addons.add` with `type: types.TOOL`
// is the only mechanism that supports it. Default values for the globals
// these read/write live in preview.tsx's `initialGlobals`.

import {
  type StorybookGlobalType,
  spacingSpecGlobalType,
  typographySpecGlobalType,
  typographyTextBoxGlobalType,
  verticalGridGlobalType,
} from '@raynd/artx-storybook-addons';

import { Select } from 'storybook/internal/components';
import { addons, types, useGlobals } from 'storybook/manager-api';

const ADDON_ID = 'artx/scoped-toolbar-tools';

interface MatchOptions {
  storyId?: string;
  viewMode?: string;
  tabId?: string;
}

/**
 * Match every story (and its docs page) whose id starts with the given
 * group prefix — e.g. every story under "Foundation/Typography" has an id
 * starting with `foundation-typography--`.
 */
function matchesStoryGroup(prefix: string) {
  return ({ storyId, viewMode, tabId }: MatchOptions) =>
    !tabId && (viewMode === 'story' || viewMode === 'docs') && !!storyId?.startsWith(prefix);
}

/** Renders a single global as a toolbar Select bound to Storybook's globals store. */
function renderGlobalSelect(id: string, globalType: StorybookGlobalType) {
  return function GlobalSelect() {
    const [globals, updateGlobals] = useGlobals();
    const currentValue = globals[id] ?? globalType.defaultValue;
    const selected = globalType.toolbar.items.find((item) => item.value === currentValue);

    return (
      <Select
        ariaLabel={globalType.name}
        tooltip={globalType.description}
        defaultOptions={[currentValue]}
        options={globalType.toolbar.items.map((item) => ({
          value: item.value,
          title: item.title,
        }))}
        showSelectedOptionTitle
        onSelect={(value) => updateGlobals({ [id]: value })}
      >
        {selected?.title ?? globalType.name}
      </Select>
    );
  };
}

const isTypographyStory = matchesStoryGroup('foundation-typography--');
const isSpacingStory = matchesStoryGroup('foundation-spacing--');

addons.register(ADDON_ID, () => {
  addons.add('artx/typography-spec', {
    type: types.TOOL,
    title: typographySpecGlobalType.name,
    match: isTypographyStory,
    render: renderGlobalSelect('typographySpec', typographySpecGlobalType),
  });

  addons.add('artx/typography-text-box', {
    type: types.TOOL,
    title: typographyTextBoxGlobalType.name,
    match: isTypographyStory,
    render: renderGlobalSelect('typographyTextBox', typographyTextBoxGlobalType),
  });

  addons.add('artx/vertical-grid', {
    type: types.TOOL,
    title: verticalGridGlobalType.name,
    match: isTypographyStory,
    render: renderGlobalSelect('verticalGrid', verticalGridGlobalType),
  });

  addons.add('artx/spacing-spec', {
    type: types.TOOL,
    title: spacingSpecGlobalType.name,
    match: isSpacingStory,
    render: renderGlobalSelect('spacingSpec', spacingSpecGlobalType),
  });
});

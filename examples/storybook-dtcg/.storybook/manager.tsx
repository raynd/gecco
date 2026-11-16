import {
  CURRENT_VIEWPORT_GLOBALS,
  type StorybookGlobalType,
  spacingSpecGlobalType,
  typographySpecGlobalType,
  typographyTextBoxGlobalType,
  verticalGridGlobalType,
} from '@raynd/gecco-storybook-addons';
// biome-ignore lint: lint/correctness/noUnusedImports
import * as React from 'react';
import { Select } from 'storybook/internal/components';
import { addons, types, useGlobals } from 'storybook/manager-api';

const ADDON_ID = 'specimens/scoped-toolbar-tools';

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
const isFoundationStory = matchesStoryGroup('foundation-');

function renderCurrentViewportStatus() {
  return function CurrentViewportTool() {
    const [globals] = useGlobals();
    const snapshot = {
      name:
        typeof globals[CURRENT_VIEWPORT_GLOBALS.name] === 'string'
          ? globals[CURRENT_VIEWPORT_GLOBALS.name]
          : undefined,
      width:
        typeof globals[CURRENT_VIEWPORT_GLOBALS.width] === 'number'
          ? globals[CURRENT_VIEWPORT_GLOBALS.width]
          : 0,
      height:
        typeof globals[CURRENT_VIEWPORT_GLOBALS.height] === 'number'
          ? globals[CURRENT_VIEWPORT_GLOBALS.height]
          : 0,
    };
    const name = snapshot.name ?? '—';
    const dimensions =
      snapshot.width > 0 && snapshot.height > 0
        ? `${snapshot.width} × ${snapshot.height}`
        : '— × —';

    return (
      <div
        role="status"
        aria-live="polite"
        aria-label={`Current viewport: ${name}, ${dimensions} pixels`}
        title={`Manifest viewport · ${name} · ${dimensions}px`}
        style={{ display: 'inline-flex', alignItems: 'center', gap: 8, whiteSpace: 'nowrap' }}
      >
        <span style={{ fontWeight: 600 }}>{name}</span>
        <span style={{ fontVariantNumeric: 'tabular-nums' }}>{dimensions}</span>
      </div>
    );
  };
}

addons.register(ADDON_ID, () => {
  addons.add('specimens/typography-spec', {
    type: types.TOOL,
    title: typographySpecGlobalType.name,
    match: isTypographyStory,
    render: renderGlobalSelect('typographySpec', typographySpecGlobalType),
  });

  addons.add('specimens/typography-text-box', {
    type: types.TOOL,
    title: typographyTextBoxGlobalType.name,
    match: isTypographyStory,
    render: renderGlobalSelect('typographyTextBox', typographyTextBoxGlobalType),
  });

  addons.add('specimens/vertical-grid', {
    type: types.TOOL,
    title: verticalGridGlobalType.name,
    match: isTypographyStory,
    render: renderGlobalSelect('verticalGrid', verticalGridGlobalType),
  });

  addons.add('specimens/spacing-spec', {
    type: types.TOOL,
    title: spacingSpecGlobalType.name,
    match: isSpacingStory,
    render: renderGlobalSelect('spacingSpec', spacingSpecGlobalType),
  });

  addons.add('specimens/current-viewport', {
    type: types.TOOL,
    title: 'Viewport',
    match: isFoundationStory,
    render: renderCurrentViewportStatus(),
  });
});

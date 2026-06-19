/**
 * Panel Resizer Script
 *
 * Handles drag-to-resize functionality for resizable panels.
 * Supports both horizontal and vertical resizing with keyboard controls.
 */

interface ResizerState {
  resizer: HTMLElement;
  direction: 'horizontal' | 'vertical';
  prevPanel: HTMLElement | null;
  nextPanel: HTMLElement | null;
  startPos: number;
  startPrevSize: number;
  startNextSize: number;
}

let activeResizer: ResizerState | null = null;

function initResizers() {
  const resizers = document.querySelectorAll<HTMLElement>('[data-resizer]');

  resizers.forEach((resizer) => {
    resizer.addEventListener('mousedown', onMouseDown);
    resizer.addEventListener('keydown', onKeyDown);
  });

  document.addEventListener('mousemove', onMouseMove);
  document.addEventListener('mouseup', onMouseUp);

  // Load saved sizes from localStorage
  loadSavedSizes();
}

function onMouseDown(e: MouseEvent) {
  const resizer = e.currentTarget as HTMLElement;
  const direction = resizer.dataset.direction as 'horizontal' | 'vertical';

  const prevPanel = resizer.previousElementSibling as HTMLElement | null;
  const nextPanel = resizer.nextElementSibling as HTMLElement | null;

  if (!prevPanel || !nextPanel) return;

  e.preventDefault();

  resizer.classList.add('resizing');
  document.body.style.cursor = direction === 'horizontal' ? 'col-resize' : 'row-resize';
  document.body.style.userSelect = 'none';

  activeResizer = {
    resizer,
    direction,
    prevPanel,
    nextPanel,
    startPos: direction === 'horizontal' ? e.clientX : e.clientY,
    startPrevSize: direction === 'horizontal' ? prevPanel.offsetWidth : prevPanel.offsetHeight,
    startNextSize: direction === 'horizontal' ? nextPanel.offsetWidth : nextPanel.offsetHeight,
  };
}

function onMouseMove(e: MouseEvent) {
  if (!activeResizer) return;

  const { direction, prevPanel, nextPanel, startPos, startPrevSize, startNextSize } = activeResizer;

  if (!prevPanel || !nextPanel) return;

  const currentPos = direction === 'horizontal' ? e.clientX : e.clientY;
  const delta = currentPos - startPos;

  const minSize = Number.parseInt(prevPanel.dataset.minSize || '100', 10);
  const maxSize = Number.parseInt(prevPanel.dataset.maxSize || '800', 10);

  let newPrevSize = startPrevSize + delta;
  let newNextSize = startNextSize - delta;

  // Enforce constraints
  if (newPrevSize < minSize) {
    newPrevSize = minSize;
    newNextSize = startPrevSize + startNextSize - minSize;
  }
  if (newPrevSize > maxSize) {
    newPrevSize = maxSize;
    newNextSize = startPrevSize + startNextSize - maxSize;
  }

  const nextMinSize = Number.parseInt(nextPanel.dataset.minSize || '100', 10);
  if (newNextSize < nextMinSize) {
    newNextSize = nextMinSize;
    newPrevSize = startPrevSize + startNextSize - nextMinSize;
  }

  if (direction === 'horizontal') {
    prevPanel.style.width = `${newPrevSize}px`;
    prevPanel.style.flexGrow = '0';
    prevPanel.style.flexShrink = '0';
  } else {
    prevPanel.style.height = `${newPrevSize}px`;
    prevPanel.style.flexGrow = '0';
    prevPanel.style.flexShrink = '0';
  }

  // Save to localStorage
  savePanelSize(prevPanel, newPrevSize);
}

function onMouseUp() {
  if (!activeResizer) return;

  activeResizer.resizer.classList.remove('resizing');
  document.body.style.cursor = '';
  document.body.style.userSelect = '';

  activeResizer = null;
}

function onKeyDown(e: KeyboardEvent) {
  const resizer = e.currentTarget as HTMLElement;
  const direction = resizer.dataset.direction as 'horizontal' | 'vertical';
  const prevPanel = resizer.previousElementSibling as HTMLElement | null;

  if (!prevPanel) return;

  const step = e.shiftKey ? 50 : 10;
  let delta = 0;

  if (direction === 'horizontal') {
    if (e.key === 'ArrowLeft') delta = -step;
    if (e.key === 'ArrowRight') delta = step;
  } else {
    if (e.key === 'ArrowUp') delta = -step;
    if (e.key === 'ArrowDown') delta = step;
  }

  if (delta === 0) return;

  e.preventDefault();

  const currentSize = direction === 'horizontal' ? prevPanel.offsetWidth : prevPanel.offsetHeight;
  const minSize = Number.parseInt(prevPanel.dataset.minSize || '100', 10);
  const maxSize = Number.parseInt(prevPanel.dataset.maxSize || '800', 10);

  let newSize = currentSize + delta;
  newSize = Math.max(minSize, Math.min(maxSize, newSize));

  if (direction === 'horizontal') {
    prevPanel.style.width = `${newSize}px`;
    prevPanel.style.flexGrow = '0';
    prevPanel.style.flexShrink = '0';
  } else {
    prevPanel.style.height = `${newSize}px`;
    prevPanel.style.flexGrow = '0';
    prevPanel.style.flexShrink = '0';
  }

  savePanelSize(prevPanel, newSize);
}

function savePanelSize(panel: HTMLElement, size: number) {
  const id = panel.dataset.panelId;
  if (id) {
    localStorage.setItem(`artx-panel-${id}`, String(size));
  }
}

function loadSavedSizes() {
  const panels = document.querySelectorAll<HTMLElement>('[data-panel-id]');

  panels.forEach((panel) => {
    const id = panel.dataset.panelId;
    if (!id) return;

    const saved = localStorage.getItem(`artx-panel-${id}`);
    if (saved) {
      const size = Number.parseInt(saved, 10);
      const direction = panel.dataset.panelDirection || 'horizontal';

      if (direction === 'horizontal') {
        panel.style.width = `${size}px`;
        panel.style.flexGrow = '0';
        panel.style.flexShrink = '0';
      } else {
        panel.style.height = `${size}px`;
        panel.style.flexGrow = '0';
        panel.style.flexShrink = '0';
      }
    }
  });
}

// Initialize on DOM ready
if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', initResizers);
} else {
  initResizers();
}

// Re-initialize on Astro page transitions
document.addEventListener('astro:page-load', initResizers);

import { cleanup } from '@testing-library/react';
import { afterEach, vi } from 'vitest';

// jsdom has no layout, so it can't scroll.
Element.prototype.scrollIntoView = vi.fn();
// It hides popovers, but can't show them.
HTMLElement.prototype.showPopover = function () {
  this.style.display = 'block';
};
HTMLElement.prototype.hidePopover = function () {
  this.style.display = '';
};

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

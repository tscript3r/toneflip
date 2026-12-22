import { mockIPC, mockWindows } from '@tauri-apps/api/mocks';
import { act, render, screen } from '@testing-library/react';
import { beforeEach, expect, test, vi } from 'vitest';
import { App } from './App';
import { sample } from './test/sample';
import { fakeTauri } from './test/tauri';

/** Tells the observers how high the page is. */
let measure: (() => void) | undefined;

class FakeResizeObserver {
  constructor(private tell: () => void) {}
  observe() {
    measure = this.tell;
    this.tell();
  }
  disconnect() {
    measure = undefined;
  }
}

const height = vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get');

beforeEach(() => {
  vi.stubGlobal('ResizeObserver', FakeResizeObserver);
  vi.useFakeTimers();
  height.mockReturnValue(473);
  delete document.documentElement.dataset.theme;
});

const frame = () => act(() => vi.advanceTimersToNextFrame());
const appear = (height: number) => ['appear', { height }];

async function start(label: 'main' | 'panel') {
  const tauri = fakeTauri(label);
  const { container, unmount } = render(<App />);
  // Lets the page finish listening.
  await act(async () => {});
  return { ...tauri, container, unmount };
}

test('asks for the state only when it already listens, and stops listening when it is closed', async () => {
  const asked: string[] = [];
  let listens = () => {};
  mockWindows('main');
  mockIPC((name) => {
    asked.push(name);
    if (name === 'plugin:event|listen')
      return new Promise<number>((done) => {
        listens = () => done(1);
      });
  });
  const { unmount } = render(<App />);
  await act(async () => {});
  expect(asked).toEqual(['plugin:event|listen']);
  await act(async () => listens());
  expect(asked).toEqual(['plugin:event|listen', 'send']);
  unmount();
  await act(async () => {});
  expect(asked).toEqual(['plugin:event|listen', 'send', 'plugin:event|unlisten']);
});

test('draws nothing until the first state comes', async () => {
  const { sent, tell, container } = await start('main');
  expect(sent).toEqual([{ type: 'ready' }]);
  expect(container.innerHTML).toBe('');
  expect(document.documentElement.dataset.theme).toBeUndefined();
  await tell(sample());
  expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Desktop');
});

test('lets the window appear once the first state is on the screen', async () => {
  const { calls, tell } = await start('main');
  frame();
  frame();
  expect(calls).toEqual([]);
  await tell(sample());
  frame();
  expect(calls).toEqual([]);
  frame();
  expect(calls).toEqual([appear(473)]);
  await tell(sample({ theme: 'dark' }));
  frame();
  frame();
  expect(calls).toHaveLength(1);
});

test('follows the theme', async () => {
  const { tell } = await start('main');
  for (const theme of ['system', 'light', 'dark'] as const) {
    await tell(sample({ theme }));
    expect(document.documentElement.dataset.theme).toBe(theme);
  }
});

test('shows the tray panel in its own window, which is always as high as the page', async () => {
  const { calls, tell } = await start('panel');
  await tell(sample());
  expect(screen.getByRole('button', { name: 'Open Toneflip' })).toBeDefined();
  frame();
  expect(calls).toEqual([]);
  frame();
  expect(calls).toEqual([appear(473)]);
  height.mockReturnValue(517);
  measure?.();
  expect(calls).toEqual([appear(473), appear(517)]);
});

test('stops measuring when it is closed', async () => {
  const { tell, unmount } = await start('panel');
  await tell(sample());
  frame();
  frame();
  unmount();
  expect(measure).toBeUndefined();
});

test('does not ask for a window when it is closed before it is on the screen', async () => {
  const { calls, tell, unmount } = await start('main');
  await tell(sample());
  unmount();
  frame();
  frame();
  expect(calls).toEqual([]);
});

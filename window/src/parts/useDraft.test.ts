import { act, renderHook } from '@testing-library/react';
import { beforeEach, expect, test, vi } from 'vitest';
import { useDraft } from './useDraft';

beforeEach(() => {
  vi.useFakeTimers();
});

function start(value: number | null = 50) {
  const send = vi.fn();
  const hook = renderHook(({ value }) => useDraft<number | null>(value, send), { initialProps: { value } });
  return {
    send,
    shown: () => hook.result.current[0],
    change: (value: number | null) => act(() => hook.result.current[1](value)),
    state: (value: number | null) => hook.rerender({ value }),
    unmount: hook.unmount,
  };
}

test('shows and sends every change at once', () => {
  const { send, shown, change } = start();
  expect(shown()).toBe(50);
  change(51);
  expect(shown()).toBe(51);
  change(52);
  expect(shown()).toBe(52);
  expect(send.mock.calls).toEqual([[51], [52]]);
});

test('does not jump back when older states arrive', () => {
  const { shown, change, state } = start();
  for (const value of [51, 52, 53]) change(value);
  state(51);
  expect(shown()).toBe(53);
  state(52);
  expect(shown()).toBe(53);
});

test('follows the state again once it has caught up', () => {
  const { shown, change, state } = start();
  change(51);
  change(52);
  state(52);
  state(70);
  expect(shown()).toBe(70);
});

test('does not take an older state for the last change if both have the same value', () => {
  const { shown, change, state } = start();
  for (const value of [51, 52, 51]) change(value);
  state(51);
  state(52);
  expect(shown()).toBe(51);
  state(51);
  state(60);
  expect(shown()).toBe(60);
});

test('shows the state again one second after the last change', () => {
  const { shown, change } = start();
  change(51);
  act(() => vi.advanceTimersByTime(900));
  change(52);
  act(() => vi.advanceTimersByTime(999));
  expect(shown()).toBe(52);
  act(() => vi.advanceTimersByTime(1));
  expect(shown()).toBe(50);
});

test('shows the state when the value is taken away', () => {
  const { send, shown, change, state } = start();
  change(51);
  state(51);
  change(null);
  expect(send).toHaveBeenLastCalledWith(null);
  expect(shown()).toBe(51);
  state(80);
  expect(shown()).toBe(80);
});

test('leaves no timer behind', () => {
  const { change, unmount } = start();
  change(51);
  unmount();
  expect(vi.getTimerCount()).toBe(0);
});

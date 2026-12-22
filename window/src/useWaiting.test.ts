import { act, renderHook } from '@testing-library/react';
import { beforeEach, expect, test, vi } from 'vitest';
import { useWaiting } from './useWaiting';

beforeEach(() => {
  vi.useFakeTimers();
});

const pass = (time: number) => act(() => vi.advanceTimersByTime(time));

function start() {
  const hook = renderHook(({ answer }) => useWaiting(answer, 500, 2000), { initialProps: { answer: 'before' } });
  const isWaiting = () => hook.result.current[0];
  expect(isWaiting()).toBe(false);
  act(() => hook.result.current[1]());
  expect(isWaiting()).toBe(true);
  return { isWaiting, answer: (answer: string) => hook.rerender({ answer }), ask: () => act(hook.result.current[1]) };
}

test('waits at least the shortest time', () => {
  const { isWaiting, answer } = start();
  pass(60);
  answer('after');
  pass(439);
  expect(isWaiting()).toBe(true);
  pass(1);
  expect(isWaiting()).toBe(false);
});

test('ends at once with an answer after the shortest time', () => {
  const { isWaiting, answer } = start();
  pass(700);
  expect(isWaiting()).toBe(true);
  answer('after');
  pass(0);
  expect(isWaiting()).toBe(false);
});

test('gives up without an answer', () => {
  const { isWaiting } = start();
  pass(1999);
  expect(isWaiting()).toBe(true);
  pass(1);
  expect(isWaiting()).toBe(false);
});

test('waits again from the start when asked again', () => {
  const { isWaiting, ask } = start();
  pass(1500);
  ask();
  pass(1500);
  expect(isWaiting()).toBe(true);
  pass(500);
  expect(isWaiting()).toBe(false);
});

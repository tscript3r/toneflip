import { act, fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, expect, test, vi } from 'vitest';
import type { Monitor } from '../protocol';
import { monitorsOf, sample } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { ConnectionRow } from './ConnectionRow';

const [asus] = monitorsOf(sample());
let tauri: ReturnType<typeof fakeTauri>;

beforeEach(() => {
  tauri = fakeTauri();
  vi.useFakeTimers();
});

const row = (changes: Partial<Monitor> = {}) => <ConnectionRow monitor={{ ...asus, ...changes }} />;
const result = () => screen.getByRole('status').textContent;
const pass = (time: number) => act(() => vi.advanceTimersByTime(time));

test.each([
  [{ time: 62 }, 'Answers in about 60 ms'],
  [{ time: 65 }, 'Answers in about 70 ms'],
  [{ time: 3 }, 'Answers in about 10 ms'],
  [{ time: null }, 'Does not answer'],
  [{ answers: false }, 'Does not answer'],
])('says how fast the monitor answers: %o', (changes, text) => {
  render(row(changes));
  expect(result()).toBe(text);
});

test('shows that it is testing for at least half a second', () => {
  const { rerender } = render(row());
  fireEvent.click(screen.getByRole('button', { name: 'Test' }));
  expect(tauri.sent).toEqual([{ type: 'time', screen: asus.screen }]);
  expect(result()).toBe('Testing…');
  pass(60);
  rerender(row({ time: 41 }));
  pass(439);
  expect(result()).toBe('Testing…');
  pass(1);
  expect(result()).toBe('Answers in about 40 ms');
});

test('waits longer for a slow monitor', () => {
  const { rerender } = render(row());
  fireEvent.click(screen.getByRole('button', { name: 'Test' }));
  pass(900);
  expect(result()).toBe('Testing…');
  rerender(row({ answers: false, time: null }));
  pass(0);
  expect(result()).toBe('Does not answer');
});

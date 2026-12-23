import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, expect, test } from 'vitest';
import type { Test } from '../protocol';
import { level, monitorsOf, sample } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { TestRow } from './TestRow';

const [, lenovo] = monitorsOf(sample());
let tauri: ReturnType<typeof fakeTauri>;

beforeEach(() => {
  tauri = fakeTauri();
});

const row = (test: Test | null, testing = false) => <TestRow monitor={{ ...lenovo, test }} testing={testing} />;
const start = () => screen.getByRole<HTMLButtonElement>('button', { name: 'Test my monitor' });
const status = () => screen.getByRole('status').textContent;

test('explains the test and starts it', async () => {
  render(row(null));
  expect(screen.getByText('Test this model')).toBeDefined();
  expect(screen.getByText(/^Toneflip tries every setting in every picture mode and puts it back\./)).toBeDefined();
  expect(screen.getByText(/Don’t use the monitor’s own buttons until it is done\.$/)).toBeDefined();
  expect(status()).toBe('');
  await userEvent.click(start());
  expect(tauri.sent).toEqual([{ type: 'test', screen: lenovo.screen }]);
});

test('does not start while another monitor is tested', () => {
  render(row(null, true));
  expect(start().disabled).toBe(true);
});

test('shows how far the test is, and cancels it with the same key', async () => {
  const { rerender } = render(row(null));
  await userEvent.tab();
  await userEvent.keyboard('{Enter}');
  rerender(row({ step: 'running', done: 30, total: 120 }, true));
  expect(screen.getByText('Testing this model')).toBeDefined();
  const progress = screen.getByRole<HTMLProgressElement>('progressbar', { name: 'Progress of the test' });
  expect([progress.value, progress.max]).toEqual([30, 120]);
  expect(status()).toBe('');
  expect(document.activeElement?.textContent).toBe('Cancel');
  await userEvent.keyboard('{Enter}');
  expect(tauri.sent).toEqual([{ type: 'test', screen: lenovo.screen }, { type: 'stop-test' }]);
});

test('waits until everything is back', () => {
  render(row({ step: 'stopping' }, true));
  expect(screen.getByText('Testing this model')).toBeDefined();
  expect(status()).toBe('Putting everything back…');
  expect(screen.queryByRole('button')).toBeNull();
  expect(screen.queryByRole('progressbar')).toBeNull();
});

test.each([
  ['busy', 'Close your games and turn HDR off first. Then try again.'],
  ['interrupted', 'The test stopped because a game started or the monitors changed. Everything is back as it was.'],
  [
    'no-answer',
    'The monitor stopped answering, so some settings may not be back. Check the picture in its own menu, then try again.',
  ],
] as const)('says why the test failed, and can be tried again: %s', async (why, text) => {
  render(row({ step: 'failed', why }));
  expect(screen.getByText('Test this model')).toBeDefined();
  expect(status()).toBe(text);
  await userEvent.click(start());
  expect(tauri.sent).toEqual([{ type: 'test', screen: lenovo.screen }]);
});

test('asks for the names at the end', () => {
  render(row({ step: 'naming', modes: [{ level: level(7), name: 'FPS' }] }, true));
  expect(screen.getByRole('heading', { name: 'Check the names of the picture modes' })).toBeDefined();
  expect(screen.queryByText('Testing this model')).toBeNull();
});

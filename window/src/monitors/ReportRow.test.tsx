import { act, fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, expect, test, vi } from 'vitest';
import { monitorsOf, sample } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { ReportRow } from './ReportRow';

const [, lenovo] = monitorsOf(sample());
let tauri: ReturnType<typeof fakeTauri>;

beforeEach(() => {
  tauri = fakeTauri();
  vi.useFakeTimers();
});

const row = (report: string | null) => <ReportRow monitor={{ ...lenovo, report }} />;
const button = () => screen.getByRole<HTMLButtonElement>('button');
const pass = (time: number) => act(() => vi.advanceTimersByTime(time));
const opened = (file: string) => ['open', { target: 'report', file }];

test('makes a report and opens it once', () => {
  const { rerender } = render(row(null));
  expect(button().textContent).toBe('Make a report');
  fireEvent.click(button());
  expect(tauri.sent).toEqual([{ type: 'report', screen: lenovo.screen }]);
  expect(button().textContent).toBe('Making a report…');
  expect(button().disabled).toBe(true);

  rerender(row('LEN61F0.txt'));
  rerender(row('LEN61F0.txt'));
  expect(button().textContent).toBe('Make a report');
  expect(button().disabled).toBe(false);
  expect(screen.getByText('Saved as LEN61F0.txt')).toBeDefined();
  expect(tauri.calls).toEqual([opened('LEN61F0.txt')]);

  rerender(row('LEN61F0-2.txt'));
  expect(tauri.calls).toEqual([opened('LEN61F0.txt'), opened('LEN61F0-2.txt')]);
});

test('opens a new report with the old name, if the old one is gone first', () => {
  const { rerender } = render(row('LEN61F0.txt'));
  fireEvent.click(button());
  rerender(row(null));
  expect(button().disabled).toBe(true);
  rerender(row('LEN61F0.txt'));
  expect(button().disabled).toBe(false);
  expect(tauri.calls).toEqual([opened('LEN61F0.txt')]);
});

test('does not open a report from before', () => {
  render(row('LEN61F0.txt'));
  expect(screen.getByText('Saved as LEN61F0.txt')).toBeDefined();
  expect(tauri.calls).toEqual([]);
});

test('can be tried again if no report comes', () => {
  render(row(null));
  fireEvent.click(button());
  pass(29_999);
  expect(button().disabled).toBe(true);
  pass(1);
  expect(button().disabled).toBe(false);
});

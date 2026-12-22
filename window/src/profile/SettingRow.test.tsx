import { act, fireEvent, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import type { Setting } from '../protocol';
import { id, level, monitorsOf, sample } from '../test/sample';
import type { ShownSetting } from '../view';
import { SettingRow } from './SettingRow';

const setting = (name: string) => monitorsOf(sample())[0].settings.find((one) => one.id === id(name)) as Setting;

const row = (shown: Partial<ShownSetting> & { setting: Setting }, onSet = vi.fn()) => (
  <SettingRow shown={{ level: level(0), own: false, fixed: false, ...shown }} given="From mode" onSet={onSet} />
);

const slider = () => screen.getByRole<HTMLInputElement>('slider', { name: 'Brightness' });
const slide = (value: number) => fireEvent.change(slider(), { target: { value } });

test('sets a choice', async () => {
  const onSet = vi.fn();
  render(row({ setting: setting('gamma'), level: level(120) }, onSet));
  expect(screen.getByRole<HTMLInputElement>('radio', { name: '2.2' }).checked).toBe(true);
  expect(screen.getByText('From mode')).toBeDefined();
  expect(screen.queryByRole('button', { name: 'Reset Gamma' })).toBeNull();
  await userEvent.click(screen.getByRole('radio', { name: '1.8' }));
  expect(onSet.mock.calls).toEqual([[80]]);
});

test('makes the mode’s level the profile’s own with one click', async () => {
  const onSet = vi.fn();
  render(row({ setting: setting('gamma'), level: level(120) }, onSet));
  await userEvent.click(screen.getByRole('radio', { name: '2.2' }));
  expect(onSet.mock.calls).toEqual([[120]]);
});

test('resets an own level', async () => {
  const onSet = vi.fn();
  render(row({ setting: setting('brightness'), level: level(90), own: true }, onSet));
  expect(screen.queryByText('From mode')).toBeNull();
  await userEvent.click(screen.getByRole('button', { name: 'Reset Brightness' }));
  expect(onSet.mock.calls).toEqual([[null]]);
});

test('sends every step of a drag and shows it before the state does', () => {
  const onSet = vi.fn();
  const brightness = setting('brightness');
  const { rerender } = render(row({ setting: brightness, level: level(90), own: true }, onSet));
  slide(80);
  slide(70);
  expect(onSet.mock.calls).toEqual([[80], [70]]);
  expect(slider().value).toBe('70');
  expect(screen.getByText('70')).toBeDefined();
  rerender(row({ setting: brightness, level: level(80), own: true }, onSet));
  expect(slider().value).toBe('70');
});

test('shows the mode’s level at once after a reset', () => {
  const brightness = setting('brightness');
  const { rerender } = render(row({ setting: brightness, level: level(90), own: true }));
  slide(80);
  fireEvent.click(screen.getByRole('button', { name: 'Reset Brightness' }));
  rerender(row({ setting: brightness, level: level(100) }));
  expect(slider().value).toBe('100');
});

test('can’t be changed while it is fixed', async () => {
  const onSet = vi.fn();
  const { rerender } = render(row({ setting: setting('gamma'), level: level(120), fixed: true }, onSet));
  const radios = screen.getAllByRole<HTMLInputElement>('radio');
  expect(radios.map(({ disabled }) => disabled)).toEqual(radios.map(() => true));
  await userEvent.click(screen.getByRole('radio', { name: '1.8' }));
  expect(onSet).not.toHaveBeenCalled();

  rerender(row({ setting: setting('brightness'), level: level(20), fixed: true }, onSet));
  expect(slider().disabled).toBe(true);
  expect(slider().value).toBe('20');
  expect(screen.getByText('Fixed')).toBeDefined();
});

test('shows a held level even while the last drag still waits for the state', () => {
  vi.useFakeTimers();
  const brightness = setting('brightness');
  const { rerender } = render(row({ setting: brightness, level: level(90), own: true }));
  slide(80);
  rerender(row({ setting: brightness, level: level(20), fixed: true }));
  expect(slider().value).toBe('20');
  act(() => vi.runAllTimers());
  expect(slider().value).toBe('20');
});

test('says when a level is not known', () => {
  const { rerender } = render(row({ setting: setting('brightness'), level: undefined }));
  expect(slider().getAttribute('aria-valuetext')).toBe('Unknown');
  expect(screen.getByText('–')).toBeDefined();
  rerender(row({ setting: setting('gamma'), level: undefined }));
  expect(screen.queryByRole('radio', { checked: true })).toBeNull();
});

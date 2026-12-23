import { fireEvent, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, expect, test } from 'vitest';
import type { ProfileId, ProgramName, State } from '../protocol';
import { RACING, sample, TARKOV } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { MainWindow } from './MainWindow';

let tauri: ReturnType<typeof fakeTauri>;

beforeEach(() => {
  tauri = fakeTauri();
});

const title = () => screen.getByRole('heading', { level: 1 }).textContent;
const click = (name: string | RegExp) => userEvent.click(screen.getByRole('button', { name }));

function open(state: State = sample()) {
  const { rerender } = render(<MainWindow state={state} />);
  return (state: State) => rerender(<MainWindow state={state} />);
}

test('opens with the profile that is on, and stays there', () => {
  const tell = open(sample({ active: TARKOV, reason: 'game' }));
  expect(title()).toBe('Escape from Tarkov');
  tell(sample());
  expect(title()).toBe('Escape from Tarkov');
});

test('goes from page to page', async () => {
  open();
  await click(/^Counter-Strike 2/);
  expect(title()).toBe('Counter-Strike 2');
  await click('Settings');
  expect(title()).toBe('Settings');
  await click('Monitors');
  expect(title()).toBe('Monitors');
  await click('Add');
  expect(title()).toBe('Add a program');
  await click('Cancel');
  expect(title()).toBe('Counter-Strike 2');
});

test('goes to the Desktop profile from the Monitors page', async () => {
  open(sample({ active: TARKOV }));
  await click('Monitors');
  await click('Desktop profile');
  expect(title()).toBe('Desktop');
});

test('goes to the Monitors page if no monitor may be changed', async () => {
  const state = sample();
  for (const monitor of state.monitors) monitor.allowed = false;
  open(state);
  await click('Open Monitors');
  expect(title()).toBe('Monitors');
});

test('ends the live preview when another profile is opened', async () => {
  open(sample({ active: TARKOV, reason: 'showing' }));
  await click(/^Escape from Tarkov/);
  await click('Settings');
  expect(tauri.sent).toEqual([]);
  await click(/^Counter-Strike 2/);
  expect(tauri.sent).toEqual([{ type: 'show', profile: null }]);
});

test('sends nothing when another profile is opened otherwise', async () => {
  open(sample({ active: TARKOV, reason: 'game' }));
  await click(/^Counter-Strike 2/);
  expect(tauri.sent).toEqual([]);
});

test('keeps the chosen monitor from profile to profile', async () => {
  const state = sample();
  for (const monitor of state.monitors) monitor.allowed = true;
  open(state);
  await userEvent.click(screen.getByRole('radio', { name: 'T24h-20' }));
  await click(/^Counter-Strike 2/);
  expect(screen.getByRole<HTMLInputElement>('radio', { name: 'T24h-20' }).checked).toBe(true);
});

test('leaves a value that still waits for the state with its own profile', async () => {
  open(sample({ active: TARKOV }));
  const brightness = () => screen.getByRole<HTMLInputElement>('slider', { name: 'Brightness' });
  fireEvent.change(brightness(), { target: { value: 40 } });
  expect(brightness().value).toBe('40');
  await click(/^Desktop/);
  expect(brightness().value).toBe('65');
});

test('opens a game that was added', async () => {
  const tell = open();
  await click('Add');
  await userEvent.click(screen.getByRole('radio', { name: /^Elden Ring/ }));
  await click('Add Elden Ring');
  const state = sample();
  state.profiles.push({
    name: 'Elden Ring' as ProfileId,
    programs: ['eldenring.exe' as ProgramName],
    trigger: 'visible',
    looks: {},
  });
  tell(state);
  expect(title()).toBe('Elden Ring');
});

test('opens the Desktop profile after a game was removed', async () => {
  open();
  await click(/^Counter-Strike 2/);
  await click('Remove this profile');
  await click('Remove');
  expect(tauri.sent).toEqual([{ type: 'remove', profile: RACING }]);
  expect(title()).toBe('Desktop');
});

test('shows the Desktop profile when the open one is gone', () => {
  const tell = open(sample({ active: RACING }));
  const state = sample();
  state.profiles.splice(3, 1);
  tell(state);
  expect(title()).toBe('Desktop');
});

test('starts with the monitors, then with the first game', async () => {
  const tell = open(sample({ welcomed: false }));
  expect(title()).toBe('Both monitors are ready');
  expect(screen.queryByRole('navigation')).toBeNull();
  expect(screen.getByRole('button', { name: 'Close to tray' })).toBeDefined();
  await click('Add your first program');
  expect(tauri.sent).toEqual([{ type: 'welcomed' }]);
  tell(sample());
  expect(title()).toBe('Add a program');
});

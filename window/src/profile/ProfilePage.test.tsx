import { fireEvent, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, expect, test, vi } from 'vitest';
import { DESKTOP, type ModelId, type State } from '../protocol';
import { id, level, lookOf, model, monitorsOf, profileOf, RACING, sample, TARKOV } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { ProfilePage } from './ProfilePage';

let tauri: ReturnType<typeof fakeTauri>;
const onChooseModel = vi.fn();
const onOpenMonitors = vi.fn();
const onRemoved = vi.fn();

beforeEach(() => {
  tauri = fakeTauri();
  vi.clearAllMocks();
});

const page = (state: State, name = TARKOV, model?: ModelId) => (
  <ProfilePage
    state={state}
    profile={profileOf(state, name)}
    model={model}
    onChooseModel={onChooseModel}
    onOpenMonitors={onOpenMonitors}
    onRemoved={onRemoved}
  />
);

const button = (name: string) => screen.getByRole('button', { name });
const checked = (group: string) =>
  within(screen.getByRole('radiogroup', { name: group })).queryByRole('radio', { checked: true })?.parentElement
    ?.textContent;
/** What stands at the end of each row. */
const ends = () =>
  [...document.querySelectorAll('[data-fixed]')].map(
    (row) => `${row.firstChild?.textContent}: ${row.lastChild?.textContent}`,
  );

function bothAllowed() {
  const state = sample();
  for (const monitor of state.monitors) monitor.allowed = true;
  return state;
}

test('shows a game with everything that its profile changes', () => {
  render(page(sample()));
  expect(screen.getByText('Desktop is on')).toBeDefined();
  expect(screen.getByText('No added program is visible on the XG27ACMG.')).toBeDefined();
  expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Escape from Tarkov');
  expect(screen.getAllByRole('listitem').map(({ textContent }) => textContent)).toEqual(
    expect.arrayContaining(['EscapeFromTarkov.exe', 'EscapeFromTarkovArena.exe']),
  );
  expect(screen.getByText('ASUS ROG Strix XG27ACMG')).toBeDefined();
  expect(checked('Picture mode')).toBe('FPS');
  expect(checked('Gamma')).toBe('1.8');
  expect(checked('Shadow Boost')).toBe('3');
  expect(ends()).toEqual([
    'Gamma: Reset',
    'Shadow Boost: Reset',
    'Temperature: From mode',
    'Blue light filter: Fixed',
    'Brightness: Reset',
    'Contrast: From mode',
    'Saturation: From mode',
    'VividPixel: From mode',
    'Overdrive: From mode',
  ]);
  for (const name of ['Graphics card', 'Tone curve', 'Shadow test', 'Colour test'])
    expect(screen.getByRole('heading', { level: 2, name })).toBeDefined();
});

test('explains the Desktop profile, which can’t be removed', () => {
  render(page(sample(), DESKTOP));
  expect(screen.getByText('Used whenever no other profile is on.')).toBeDefined();
  expect(screen.queryByRole('button', { name: 'Remove this profile' })).toBeNull();
  expect(screen.queryByRole('radiogroup', { name: 'On while' })).toBeNull();
});

test('changes what keeps a game’s profile on', async () => {
  const state = sample();
  const { rerender } = render(page(state));
  expect(checked('On while')).toBe('Its window is visible');
  await userEvent.click(screen.getByRole('radio', { name: 'The program runs' }));
  expect(tauri.sent).toEqual([{ type: 'trigger', profile: TARKOV, trigger: 'running' }]);
  profileOf(state, TARKOV).trigger = 'running';
  rerender(page(state));
  expect(checked('On while')).toBe('The program runs');
});

test('changes the picture mode and the settings', async () => {
  render(page(sample()));
  const profile = { profile: TARKOV, model: 'AUS1B5E' };
  await userEvent.click(screen.getByRole('radio', { name: 'Racing' }));
  await userEvent.click(screen.getByRole('radio', { name: '2.6' }));
  await userEvent.click(button('Reset Shadow Boost'));
  expect(tauri.sent).toEqual([
    { type: 'mode', ...profile, level: 5 },
    { type: 'set', ...profile, setting: 'gamma', level: 160 },
    { type: 'set', ...profile, setting: 'shadow-boost', level: null },
  ]);
});

test('fixes the brightness while the blue light filter holds it, and sends nothing for it', () => {
  const state = sample();
  const { settings } = lookOf(state, RACING, monitorsOf(state)[0]);
  settings[id('brightness')] = level(70);
  const { rerender } = render(page(state, RACING));
  const brightness = () => screen.getByRole<HTMLInputElement>('slider', { name: 'Brightness' });
  expect(brightness().value).toBe('70');

  settings[id('blue-light-filter')] = level(4);
  rerender(page(structuredClone(state), RACING));
  expect(ends()).toContain('Brightness: Fixed');
  expect(brightness().disabled).toBe(true);
  expect(brightness().value).toBe('20');

  settings[id('blue-light-filter')] = level(3);
  rerender(page(structuredClone(state), RACING));
  expect(ends()).toContain('Brightness: Reset');
  expect(brightness().value).toBe('70');
  expect(tauri.sent).toEqual([]);
});

test('moves a slider only to levels that the monitor has', () => {
  render(page(sample()));
  const step = (name: string) => screen.getByRole<HTMLInputElement>('slider', { name }).step;
  expect(['Saturation', 'VividPixel'].map(step)).toEqual(['1', '10']);
});

test('switches automatically or not', async () => {
  render(page(sample()));
  await userEvent.click(screen.getByRole('switch', { name: 'Switch automatically' }));
  expect(tauri.sent).toEqual([{ type: 'automatic', on: false }]);
});

test('shows the profile live and stops that again', async () => {
  const { rerender } = render(page(sample()));
  await userEvent.click(button('Show it now'));
  rerender(page(sample({ active: TARKOV, reason: 'showing' })));
  await userEvent.click(button('Stop showing'));
  expect(tauri.sent).toEqual([
    { type: 'show', profile: TARKOV },
    { type: 'show', profile: null },
  ]);
});

test('offers to show this profile while another one is shown or on', () => {
  const { rerender } = render(page(sample({ active: RACING, reason: 'showing' })));
  expect(button('Show it now')).toBeDefined();
  rerender(page(sample({ active: TARKOV, reason: 'game' })));
  expect(button('Show it now')).toBeDefined();
});

test('shows problems', () => {
  render(page(sample({ problems: [{ type: 'hdr', monitor: 'XG27ACMG' }] })));
  expect(screen.getByRole('heading', { name: 'HDR is on' })).toBeDefined();
});

test('lets the user choose between several monitors', async () => {
  const state = bothAllowed();
  const { rerender } = render(page(state));
  expect(checked('Monitor')).toBe('XG27ACMG');
  await userEvent.click(screen.getByRole('radio', { name: 'T24h-20' }));
  expect(onChooseModel.mock.calls).toEqual([['LEN61F0']]);

  rerender(page(state, TARKOV, model('LEN61F0')));
  expect(checked('Monitor')).toBe('T24h-20');
  expect(screen.queryByRole('heading', { name: 'Picture mode' })).toBeNull();
  expect(ends()).toEqual(['Temperature: Unchanged', 'Brightness: Unchanged', 'Contrast: Unchanged']);
  await userEvent.click(screen.getByRole('radio', { name: '9300K' }));
  expect(tauri.sent).toEqual([{ type: 'set', profile: TARKOV, model: 'LEN61F0', setting: 'temperature', level: 8 }]);
});

test('leaves a value that still waits for the state with its own monitor', () => {
  const state = bothAllowed();
  const { rerender } = render(page(state));
  fireEvent.change(screen.getByRole('slider', { name: 'Brightness' }), { target: { value: 40 } });
  rerender(page(state, TARKOV, model('LEN61F0')));
  expect(screen.getByRole<HTMLInputElement>('slider', { name: 'Brightness' }).value).toBe('75');
});

test('takes the first monitor when the chosen one is gone', () => {
  render(page(sample(), TARKOV, model('LEN61F0')));
  expect(checked('Picture mode')).toBe('FPS');
});

test('has one choice for two monitors of the same model', () => {
  const state = bothAllowed();
  const [asus, lenovo] = monitorsOf(state);
  state.monitors = [asus, { ...asus, screen: lenovo.screen, number: 2 }];
  render(page(state));
  expect(screen.queryByRole('radiogroup', { name: 'Monitor' })).toBeNull();
});

test('asks for a monitor if none may be changed', async () => {
  const state = sample();
  for (const monitor of state.monitors) monitor.allowed = false;
  render(page(state));
  expect(screen.queryByRole('heading', { name: 'Graphics card' })).toBeNull();
  await userEvent.click(button('Open Monitors'));
  expect(onOpenMonitors).toHaveBeenCalledOnce();
});

test('removes a game', async () => {
  render(page(sample()));
  await userEvent.click(button('Remove this profile'));
  await userEvent.click(button('Remove'));
  expect(tauri.sent).toEqual([{ type: 'remove', profile: TARKOV }]);
  expect(onRemoved).toHaveBeenCalledOnce();
});

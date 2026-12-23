import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, expect, test } from 'vitest';
import { DESKTOP, type State } from '../protocol';
import { sample, TARKOV } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { TrayPanel } from './TrayPanel';

let tauri: ReturnType<typeof fakeTauri>;

beforeEach(() => {
  tauri = fakeTauri('panel');
});

const heading = () => screen.getByRole('heading');
const line = () => heading().nextElementSibling as HTMLElement;
const curve = () => document.querySelector('path')?.getAttribute('fill');

test.each<[State['reason'], State['active'], string, string, RegExp]>([
  ['no-game', DESKTOP, 'Desktop', 'On while no added program is visible', /^url/],
  ['game', TARKOV, 'Escape from Tarkov', 'On while the program is visible', /^url/],
  ['running', TARKOV, 'Escape from Tarkov', 'On while the program runs', /^url/],
  ['picked', TARKOV, 'Escape from Tarkov', 'Picked by you', /^url/],
  ['showing', TARKOV, 'Escape from Tarkov', 'Shown live from the window', /^url/],
  ['paused', DESKTOP, 'Paused', 'The monitor stays as it is', /^#A6A6A6$/],
])('says what is on: %s', (reason, active, title, text, colour) => {
  render(<TrayPanel state={sample({ reason, active })} />);
  expect(heading().textContent).toBe(title);
  expect(line().textContent).toBe(text);
  expect(line().dataset.wrong).toBe('false');
  expect(curve()).toMatch(colour);
  expect(screen.getByRole<HTMLInputElement>('radio', { name: active }).checked).toBe(true);
});

test('shows a problem instead, but no advice', () => {
  const problems: State['problems'] = [
    { type: 'hdr', monitor: 'XG27ACMG' },
    { type: 'nvidia', setting: 'gamma', level: 156 },
  ];
  const { rerender } = render(<TrayPanel state={sample({ problems })} />);
  expect(line().textContent).toBe('On while no added program is visible');
  rerender(<TrayPanel state={sample({ problems: [...problems, { type: 'silent', monitor: 'XG27ACMG' }] })} />);
  expect(line().textContent).toBe('The XG27ACMG does not answer');
  expect(line().dataset.wrong).toBe('true');
});

test('picks a profile', async () => {
  render(<TrayPanel state={sample()} />);
  expect(screen.getAllByRole('radio')).toHaveLength(5);
  await userEvent.click(screen.getByRole('radio', { name: 'Escape from Tarkov' }));
  expect(tauri.sent).toEqual([{ type: 'pick', profile: TARKOV }]);
});

test('switches automatically or not, opens the window, and quits', async () => {
  render(<TrayPanel state={sample()} />);
  await userEvent.click(screen.getByRole('switch', { name: 'Switch automatically' }));
  await userEvent.click(screen.getByRole('button', { name: 'Open Toneflip' }));
  await userEvent.click(screen.getByRole('button', { name: 'Quit' }));
  expect(tauri.sent).toEqual([{ type: 'automatic', on: false }, { type: 'open-window' }, { type: 'quit' }]);
});

test('closes with Escape only', async () => {
  render(<TrayPanel state={sample()} />);
  await userEvent.keyboard('a');
  expect(tauri.calls).toEqual([]);
  await userEvent.keyboard('{Escape}');
  expect(tauri.calls.map(([name]) => name)).toEqual(['plugin:window|close']);
});

test('shows the Desktop’s curve if the active profile is not in the list', () => {
  render(<TrayPanel state={sample({ active: 'Gone' as State['active'] })} />);
  expect(document.querySelector('path')?.getAttribute('d')).toMatch(/^M0 36 L0 36.0 L3 33.0/);
});
